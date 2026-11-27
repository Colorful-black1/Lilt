//! Full-window now-playing page.
//!
//! The lyrics are the main reading surface: the cover and song facts sit on
//! the left, the lyric sheet fills the right pane, and the transport lives in a
//! slim bar along the bottom. The sheet follows playback and keeps the current
//! line in the middle of its pane.

use crate::app::{AbLoop, LiltApp, LyricsStatus, Modal};
use crate::icons::{self, Icon};
use crate::library;
use crate::model::{format_duration, LyricsSource, Page, RepeatMode, Song};
use crate::spectrum::BANDS;
use crate::theme::{cover_palette, display_font, mix, with_alpha, CoverPalette, Palette};
use crate::ui::motion;
use crate::widgets;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke,
    Ui, UiBuilder, Vec2,
};

const MAX_CONTENT_WIDTH: f32 = 2200.0;
const OUTER_MARGIN: f32 = 24.0;

pub fn now_playing(app: &mut LiltApp, ctx: &egui::Context) {
    let screen = ctx.screen_rect();
    let palette = app.palette;
    let current = app.current_song().cloned();
    let seed = current
        .as_ref()
        .map(|s| s.album.clone())
        .unwrap_or_else(|| "Lilt".to_owned());
    let target_palette = current
        .as_ref()
        .map(|song| app.cover_palette_for(ctx, song))
        .unwrap_or_else(|| cover_palette(&seed, palette.accent, true));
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
    let now = ctx.input(|input| input.time) as f32;
    let reduce_motion = motion::reduce_motion();
    let breath_id = egui::Id::new("now_playing_breath_energy");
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
    let breath = if reduce_motion {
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
        .map(|values| (values[0] + values[1] + values[2]) / 3.0)
        .unwrap_or(0.0);
    let low_id = egui::Id::new("now_playing_low_energy");
    let mut low_energy = ctx.data(|data| data.get_temp::<f32>(low_id)).unwrap_or(0.0);
    let low_target = if app.playing && !reduce_motion {
        low_target
    } else {
        0.0
    };
    let low_rate = if low_target > low_energy { 14.0 } else { 3.5 };
    low_energy += (low_target - low_energy) * (delta * low_rate).clamp(0.0, 1.0);
    ctx.data_mut(|data| data.insert_temp(low_id, low_energy));
    let audio_pulse = if app.state.settings.audio_visualizer {
        low_energy
    } else {
        0.0
    };
    // One-shot entrance for the overlay: content rises a few pixels while the
    // deep backdrop scrim clears. The cover itself starts slightly smaller.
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
    let ink = Color32::from_rgb(0xF8, 0xF3, 0xEA);
    let ink_muted = with_alpha(ink, 155);
    let mut op = palette;
    op.dark = true;
    op.text = ink;
    op.muted = ink_muted;
    op.faint = with_alpha(ink, 95);
    op.surface = with_alpha(Color32::WHITE, 10);
    op.surface_hi = with_alpha(Color32::WHITE, 18);
    op.border = with_alpha(Color32::WHITE, 26);
    op.border_strong = with_alpha(Color32::WHITE, 42);
    op.on_accent = palette.on_accent;

    let texture = current
        .as_ref()
        .and_then(|song| app.load_cover_texture(ctx, song));
    let duration = app.duration();
    let position = app.position().min(duration);
    let fraction = if duration > 0.0 {
        position / duration
    } else {
        0.0
    };
    let queue_next: Vec<(String, String, String)> = {
        let queue = app.active_queue().cloned();
        queue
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
    let lyrics_song_key = current.as_ref().map(|song| song.key.clone());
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
    let lyrics_timed = lyrics.iter().any(|(time, _)| *time > 0.0);
    let lyrics_font_size = app.state.settings.lyrics_font_size.clamp(10.0, 24.0);
    let lyrics_opacity = app.state.settings.lyrics_opacity.clamp(30, 100) as f32 / 100.0;
    let lyric_alpha = |value: u8| ((value as f32) * lyrics_opacity).round().clamp(0.0, 255.0) as u8;
    let played_base = app
        .state
        .settings
        .desktop_lyrics_played_color
        .map(|[r, g, b]| Color32::from_rgb(r, g, b))
        .unwrap_or(palette.accent);
    let unplayed_base = app
        .state
        .settings
        .desktop_lyrics_unplayed_color
        .map(|[r, g, b]| Color32::from_rgb(r, g, b))
        .unwrap_or(ink);
    let active_color = with_alpha(played_base, lyric_alpha(255));
    let played_color = with_alpha(played_base, lyric_alpha(115));
    let unplayed_color = with_alpha(unplayed_base, lyric_alpha(185));
    let lyric_size = (lyrics_font_size * 1.55).clamp(18.0, 34.0);

    let mut close = false;
    let mut toggle_play = false;
    let mut next = false;
    let mut prev = false;
    let mut toggle_shuffle = false;
    let mut cycle_repeat = false;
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
    let mut toggle_ab = false;
    let mut toggle_stop_after = false;
    let mut lyric_actions = LyricActions::default();

    egui::Area::new(egui::Id::new("now_playing_overlay"))
        .fixed_pos(screen.min)
        .order(egui::Order::Foreground)
        .fade_in(false)
        .show(ctx, |ui| {
            ui.set_min_size(screen.size());
            let rect = ui.max_rect();
            widgets::vertical_gradient(
                ui.painter(),
                rect,
                mix(cp.base, Color32::BLACK, 0.58),
                mix(cp.deep, Color32::BLACK, 0.82),
            );
            let clip = ui.painter().with_clip_rect(rect);
            let drift = if reduce_motion {
                0.0
            } else {
                (now * 0.018).sin() * 0.045
            };
            let pulse = if app.playing && !reduce_motion {
                0.5 + 0.5 * (now * 0.42).sin()
            } else {
                0.0
            };
            let short = rect.width().min(rect.height());
            clip.circle_filled(
                egui::pos2(
                    rect.right() - rect.width() * (0.10 + drift),
                    rect.top() + rect.height() * (0.08 + drift * 0.55),
                ),
                short * (0.34 + pulse * 0.02 + audio_pulse * 0.035),
                with_alpha(
                    cp.tint,
                    (28.0 + pulse * 7.0 + audio_pulse * 30.0).round() as u8,
                ),
            );
            clip.circle_filled(
                egui::pos2(
                    rect.left() + rect.width() * (0.04 + drift * 0.4),
                    rect.bottom() - rect.height() * 0.04,
                ),
                short * (0.28 + audio_pulse * 0.03),
                with_alpha(
                    cp.glow,
                    (24.0 + pulse * 5.0 + audio_pulse * 26.0).round() as u8,
                ),
            );
            clip.circle_filled(
                egui::pos2(
                    rect.left() + rect.width() * 0.72,
                    rect.bottom() + rect.height() * 0.16,
                ),
                short * 0.40,
                with_alpha(cp.base, 26),
            );

            let content_width = (screen.width() - OUTER_MARGIN * 2.0)
                .min(MAX_CONTENT_WIDTH)
                .max(560.0);
            let bottom_h = 94.0;

            ui.allocate_ui_with_layout(
                Vec2::new(screen.width(), screen.height()),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add_space(6.0 + lift);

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
                                mix(cp.deep, ink, 0.08),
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
                                        .font(display_font(13.0))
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
                                    .unwrap_or_else(|| app.t("LOCAL MUSIC", "本地音乐").to_owned());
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
                                    mix(cp.deep, ink, 0.08),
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
                            });
                        },
                    );
                    ui.add_space(4.0);

                    let body_h = (screen.bottom() - 10.0 - bottom_h - ui.cursor().top()).max(250.0);
                    let left_w = 300.0_f32
                        .min((content_width - 280.0).max(200.0))
                        .min(content_width - 260.0);
                    let right_w = content_width - left_w - 28.0;

                    let (body_rect, _) =
                        ui.allocate_exact_size(Vec2::new(content_width, body_h), Sense::hover());
                    child_ui(ui, body_rect, Layout::left_to_right(Align::Min), |ui| {
                        let (left_rect, _) =
                            ui.allocate_exact_size(Vec2::new(left_w, body_h), Sense::hover());
                        child_ui(ui, left_rect, Layout::top_down(Align::Min), |ui| {
                            left_column(
                                ui,
                                app,
                                current.as_ref(),
                                texture.as_ref(),
                                &seed,
                                &palette,
                                cp.glow,
                                audio_pulse,
                                spectrum_values,
                                ink,
                                ink_muted,
                                left_w,
                                body_h,
                                breath * (0.96 + 0.04 * enter),
                                &mut toggle_fav,
                                &mut open_queue,
                                &mut open_playlist,
                                &mut locate_current,
                                &mut toggle_desktop,
                            );
                        });

                        ui.add_space(28.0);

                        let (pane_rect, _) =
                            ui.allocate_exact_size(Vec2::new(right_w, body_h), Sense::hover());
                        let inner = pane_rect.shrink2(Vec2::new(4.0, 0.0));
                        child_ui(ui, inner, Layout::top_down(Align::Min), |ui| {
                            right_pane(
                                ui,
                                app,
                                current.as_ref(),
                                &lyrics,
                                lyrics_timed,
                                lyrics_offset_ms,
                                lyrics_status.clone(),
                                lyrics_source,
                                &queue_next,
                                &op,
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
                        });
                    });
                    let (bar_rect, _) =
                        ui.allocate_exact_size(Vec2::new(screen.width(), bottom_h), Sense::hover());
                    child_ui(ui, bar_rect, Layout::top_down(Align::Min), |ui| {
                        transport_bar(
                            ui,
                            app,
                            &op,
                            ink,
                            ink_muted,
                            screen.width(),
                            content_width - 32.0,
                            fraction,
                            position,
                            duration,
                            &mut seek,
                            &mut toggle_shuffle,
                            &mut prev,
                            &mut toggle_play,
                            &mut next,
                            &mut cycle_repeat,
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
            if enter < 1.0 {
                // The overlay starts on the deep backdrop colour and clears in
                // one short fade, which hides the hard cut from the page below.
                ui.painter().rect_filled(
                    rect,
                    0.0,
                    with_alpha(cp.deep, ((1.0 - enter) * 225.0).round() as u8),
                );
            }
        });

    crate::ui::shell::queue_overlay(app, ctx, &op, mix(cp.deep, Color32::BLACK, 0.86), 62);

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
    if toggle_shuffle {
        app.toggle_shuffle();
    }
    if cycle_repeat {
        app.cycle_repeat();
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
        if lyric_actions.start_ai {
            app.start_ai_lyrics(key);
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
    palette: &Palette,
    glow_color: Color32,
    glow_energy: f32,
    spectrum: Option<[f32; BANDS]>,
    ink: Color32,
    ink_muted: Color32,
    left_w: f32,
    body_h: f32,
    breath: f32,
    toggle_fav: &mut bool,
    open_queue: &mut bool,
    open_playlist: &mut bool,
    locate_current: &mut bool,
    toggle_desktop: &mut bool,
) {
    let cover = (body_h - 220.0).clamp(180.0, 300.0).min(left_w);
    let offset = ((body_h - (cover + 195.0)) * 0.42).clamp(0.0, 48.0);
    ui.add_space(offset);
    let (cover_rect, _) = ui.allocate_exact_size(Vec2::splat(cover), Sense::hover());
    let display_rect = Rect::from_center_size(cover_rect.center(), Vec2::splat(cover * breath));
    // The halo is driven by the real low bands, so bass notes visibly bloom
    // around the cover while quiet passages settle back to a thin edge.
    let halo = display_rect.expand(10.0 + 18.0 * glow_energy);
    ui.painter().rect_filled(
        halo,
        24.0,
        with_alpha(glow_color, (14.0 + 52.0 * glow_energy).round() as u8),
    );
    ui.painter().rect_filled(
        display_rect.expand(8.0),
        20.0,
        with_alpha(Color32::BLACK, 110),
    );
    ui.painter().rect_filled(
        display_rect.expand(3.0),
        17.0,
        with_alpha(palette.accent, 18),
    );
    if let Some(texture) = texture {
        ui.put(
            display_rect,
            egui::Image::new(texture)
                .fit_to_exact_size(display_rect.size())
                .corner_radius(16.0),
        );
    } else {
        widgets::draw_cover(ui.painter(), display_rect, seed, palette);
    }
    ui.add_space(14.0);
    ui.set_width(left_w);

    let title = current
        .map(|s| s.display_title().to_owned())
        .unwrap_or_else(|| app.t("Nothing playing", "暂无播放").to_owned());
    let title_size = (cover * 0.085).clamp(20.0, 25.0);
    ui.add(
        egui::Label::new(
            RichText::new(title.clone())
                .font(display_font(title_size))
                .color(ink),
        )
        .truncate(),
    )
    .on_hover_text(title);
    ui.add_space(1.0);
    let artist = current
        .map(|s| s.display_artist().to_owned())
        .unwrap_or_else(|| "—".to_owned());
    ui.add(
        egui::Label::new(
            RichText::new(artist.clone())
                .size(12.5)
                .color(with_alpha(ink, 190)),
        )
        .truncate(),
    )
    .on_hover_text(artist);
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
    ui.add(egui::Label::new(RichText::new(meta.clone()).size(10.0).color(ink_muted)).truncate())
        .on_hover_text(meta);
    if let Some(song) = current {
        ui.add_space(5.0);
        ui.horizontal(|ui| {
            for text in [
                song.format.clone(),
                format!("{:.1} kHz", song.sample_rate as f32 / 1000.0),
                format!("{} kb/s", song.bitrate),
            ] {
                egui::Frame::NONE
                    .stroke(Stroke::new(1.0, with_alpha(ink, 32)))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(5, 1))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(text)
                                .size(8.5)
                                .color(with_alpha(ink, 145))
                                .strong(),
                        );
                    });
            }
        });
    }
    if app.state.settings.audio_visualizer {
        if let Some(values) = spectrum {
            ui.add_space(8.0);
            widgets::spectrum_bars(ui, &values, palette, left_w.min(280.0), 30.0);
        }
    }
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        if let Some(song) = current {
            if icons::icon_button(
                ui,
                Icon::Heart,
                30.0,
                if song.favorite {
                    palette.accent
                } else {
                    with_alpha(ink, 140)
                },
                with_alpha(ink, 18),
                app.t("Favorite", "收藏"),
            )
            .clicked()
            {
                *toggle_fav = true;
            }
            if icons::icon_button(
                ui,
                Icon::PlaylistAdd,
                30.0,
                with_alpha(ink, 165),
                with_alpha(ink, 18),
                app.t("Add to playlist", "加入歌单"),
            )
            .clicked()
            {
                *open_playlist = true;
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
                palette.accent
            } else {
                with_alpha(ink, 165)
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
            with_alpha(ink, 165),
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
                palette.accent
            } else {
                with_alpha(ink, 165)
            },
            with_alpha(ink, 18),
            app.t("Desktop lyrics", "桌面歌词"),
        )
        .clicked()
        {
            *toggle_desktop = true;
        }
    });
}

#[derive(Default)]
struct LyricActions {
    start_ai: bool,
    retry: bool,
    candidates: bool,
}

#[allow(clippy::too_many_arguments)]
fn right_pane(
    ui: &mut Ui,
    app: &LiltApp,
    current: Option<&Song>,
    lyrics: &[(f64, String)],
    lyrics_timed: bool,
    lyrics_offset_ms: i64,
    lyrics_status: LyricsStatus,
    lyrics_source: LyricsSource,
    queue_next: &[(String, String, String)],
    op: &Palette,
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
        if pane_tab(
            ui,
            app.t("Lyrics", "歌词"),
            *show_lyrics,
            ink,
            app.palette.accent,
        )
        .clicked()
        {
            *show_lyrics = true;
        }
        if pane_tab(
            ui,
            app.t("Details", "详情"),
            !*show_lyrics,
            ink,
            app.palette.accent,
        )
        .clicked()
        {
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
                if icons::icon_button(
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
                if app.state.settings.online_lyrics && current.is_some() {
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
    ui.add_space(2.0);
    widgets::divider(ui, op);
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
                details_body(ui, app, current, queue_next, op, ink, ink_muted);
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
            .iter()
            .enumerate()
            .rev()
            .find(|(_, (time, _))| *time <= lyric_position + 0.1)
            .map(|(index, _)| index)
    } else {
        None
    };
    let auto_id = egui::Id::new((
        "now_playing_lyric_auto",
        current.map(|song| song.key.clone()),
    ));
    let last_active: Option<usize> = ui.data(|data| data.get_temp(auto_id));
    let scroll_area = ScrollArea::vertical()
        .id_salt(("now_playing_lyrics", current.map(|song| song.key.clone())))
        .max_height(list_h)
        .auto_shrink([false, false])
        .scroll_bar_visibility(egui::containers::scroll_area::ScrollBarVisibility::AlwaysHidden);
    scroll_area.show(ui, |ui| {
        let width = ui.available_width().max(120.0);
        let pad = (list_h * 0.36).clamp(28.0, 180.0);
        ui.add_space(pad);
        for (index, (time, line)) in lyrics.iter().enumerate() {
            let active = Some(index) == active_line;
            let played = active_line.is_some_and(|current| index < current);
            let base_color = if active {
                active_color
            } else if played {
                played_color
            } else {
                unplayed_color
            };
            let target_size = if active { lyric_size + 3.0 } else { lyric_size };
            let size_id = egui::Id::new((
                "now_playing_lyric_size",
                current.map(|song| song.key.clone()),
                index,
            ));
            let emphasis_id = egui::Id::new((
                "now_playing_lyric_emphasis",
                current.map(|song| song.key.clone()),
                index,
            ));
            let size = if motion::reduce_motion() {
                target_size
            } else {
                ui.ctx()
                    .animate_value_with_time(size_id, target_size, motion::FAST_SECONDS)
            };
            let emphasis = if motion::reduce_motion() {
                1.0
            } else {
                ui.ctx().animate_value_with_time(
                    emphasis_id,
                    if active { 1.0 } else { 0.76 },
                    motion::FAST_SECONDS,
                )
            };
            let color = with_alpha(
                base_color,
                (base_color.a() as f32 * emphasis).clamp(0.0, 255.0) as u8,
            );
            let display_line = if app.state.settings.lyrics_translation {
                line.as_str()
            } else {
                library::lyric_original(line)
            };
            let response = lyric_line(ui, width, display_line, size, color, active);
            response.context_menu(|ui| {
                if ui.button(app.t("Lyrics search…", "歌词搜索…")).clicked() {
                    actions.candidates = true;
                    ui.close_menu();
                }
            });
            if response.clicked() && lyrics_timed {
                *seek = Some(
                    (library::lyrics_seek_time(*time, *lyrics_offset_ms_out) / duration.max(1.0))
                        .clamp(0.0, 1.0),
                );
            }
            if active && last_active != Some(index) {
                ui.scroll_to_rect(response.rect, Some(Align::Center));
            }
        }
        ui.add_space(pad);
        ui.data_mut(|data| data.insert_temp(auto_id, active_line));
    });
}

fn pane_tab(
    ui: &mut Ui,
    label: &str,
    active: bool,
    ink: Color32,
    accent: Color32,
) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(11.5),
        if active { ink } else { with_alpha(ink, 120) },
    );
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 8.0, 30.0), Sense::click());
    ui.painter().galley(
        Pos2::new(rect.left() + 4.0, rect.center().y - galley.size().y / 2.0),
        galley,
        if active { ink } else { with_alpha(ink, 120) },
    );
    if active {
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left() + 4.0, rect.bottom() - 3.0),
                Vec2::new((rect.width() - 8.0).max(8.0), 2.0),
            ),
            1.0,
            accent,
        );
    }
    response
}

fn lyric_line(
    ui: &mut Ui,
    width: f32,
    text: &str,
    size: f32,
    color: Color32,
    active: bool,
) -> egui::Response {
    let wrap_width = (width - 28.0).max(80.0);
    let (original, translation) = match text.split_once('\n') {
        Some((original, translation)) if !translation.trim().is_empty() => {
            (original, Some(translation))
        }
        _ => (text, None),
    };
    let main = ui.painter().layout(
        original.to_owned(),
        FontId::proportional(size),
        color,
        wrap_width,
    );
    let translated = translation.map(|translation| {
        let muted = with_alpha(color, (color.a() as f32 * 0.66) as u8);
        ui.painter().layout(
            translation.to_owned(),
            FontId::proportional((size * 0.72).max(10.0)),
            muted,
            wrap_width,
        )
    });
    let gap = 2.0;
    let text_height = main.size().y
        + translated
            .as_ref()
            .map(|galley| galley.size().y + gap)
            .unwrap_or(0.0);
    let height = (text_height + size * 0.95).max(24.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    if !active && response.hovered() {
        ui.painter().rect_filled(
            rect.shrink2(Vec2::new(8.0, 2.0)),
            9.0,
            with_alpha(Color32::WHITE, 5),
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
            Stroke::new(2.0, color),
        );
    }
    ui.painter().galley(main_position, main, color);
    if let Some(galley) = translated {
        y += text_height - galley.size().y;
        let position = Pos2::new(rect.center().x - galley.size().x * 0.5, y);
        let muted = with_alpha(color, (color.a() as f32 * 0.66) as u8);
        ui.painter().galley(position, galley, muted);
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
        LyricsStatus::AiFetching => spinner(app.t("Asking the AI provider…", "正在请求 AI…")),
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
            ui.horizontal_wrapped(|ui| {
                if widgets::ghost_button(ui, app.t("Retry", "重试"), Some(Icon::Refresh), op)
                    .clicked()
                {
                    actions.retry = true;
                }
                if widgets::ghost_button(ui, app.t("AI lyrics", "AI 获取"), Some(Icon::Sparkle), op)
                    .clicked()
                {
                    actions.start_ai = true;
                }
            });
        }
        LyricsStatus::Idle => {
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
    if !app.state.settings.online_lyrics {
        ui.add_space(4.0);
        ui.label(
            RichText::new(app.t(
                "Online lyrics are off. Enable them in Settings.",
                "在线歌词已关闭，可在设置中开启。",
            ))
            .size(10.0)
            .color(ink_muted),
        );
    } else if !app.ai_key_saved
        && !matches!(status, LyricsStatus::Fetching | LyricsStatus::AiFetching)
    {
        ui.add_space(4.0);
        ui.label(
            RichText::new(app.t(
                "AI fallback needs an API key in Settings.",
                "AI 兜底需要先在设置中填写 API Key。",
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
        if app.ai_key_saved
            && widgets::ghost_button(ui, app.t("AI lyrics", "AI 获取"), Some(Icon::Sparkle), op)
                .clicked()
        {
            actions.start_ai = true;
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
    ink: Color32,
    ink_muted: Color32,
) {
    ui.label(
        RichText::new(app.t("Up next", "接下来"))
            .font(display_font(16.0))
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
                widgets::draw_cover(ui.painter(), cover, album, &app.palette);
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
    ink: Color32,
    ink_muted: Color32,
    screen_width: f32,
    width: f32,
    fraction: f64,
    position: f64,
    duration: f64,
    seek: &mut Option<f64>,
    toggle_shuffle: &mut bool,
    prev: &mut bool,
    toggle_play: &mut bool,
    next: &mut bool,
    cycle_repeat: &mut bool,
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
        Pos2::new(ui.cursor().left() + outer_pad, ui.cursor().top()),
        Pos2::new(
            ui.cursor().left() + screen_width - outer_pad,
            (ui.max_rect().bottom() - 8.0).max(ui.cursor().top()),
        ),
    );
    child_ui(ui, content_rect, Layout::top_down(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let (seek_row, _) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::hover());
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
                widgets::seek_bar_timed(ui, fraction, position, duration, op, 30.0).changed
            {
                *seek = Some(value);
            }
        });
        ui.add_space(2.0);

        let play_size = 54.0;
        let skip_size = 38.0;
        let edge_size = 34.0;
        let row_h = play_size;
        let spacing = ui.spacing().item_spacing.x;
        let transport_w = edge_size * 2.0 + skip_size * 2.0 + play_size + spacing * 4.0;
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
        let stop_label = if app.stop_after_current {
            format!("{} ✓", app.t("Stop after this song", "本曲结束后停止"))
        } else {
            app.t("Stop after this song", "本曲结束后停止").to_owned()
        };
        let desktop_label = if app.state.settings.desktop_lyrics {
            app.t("Desktop lyrics ✓", "桌面歌词 ✓")
        } else {
            app.t("Desktop lyrics", "桌面歌词")
        };
        let speed_label = format!(
            "{} {:.2}×",
            app.t("Speed", "速度"),
            app.state.settings.playback_speed
        );
        let compact_ab = if app.ab_loop.is_some() {
            "A-B ✓".to_owned()
        } else {
            "A-B".to_owned()
        };
        let compact_stop = if app.stop_after_current {
            format!("{} ✓", app.t("Stop after", "本曲后停止"))
        } else {
            app.t("Stop after", "本曲后停止").to_owned()
        };
        let compact_desktop = if app.state.settings.desktop_lyrics {
            format!("{} ✓", app.t("Desktop", "桌面"))
        } else {
            app.t("Desktop", "桌面").to_owned()
        };
        let compact_speed = format!("{:.2}×", app.state.settings.playback_speed);

        let row_top = ui.cursor().top()
            + ((content_rect.bottom() - ui.cursor().top() - row_h) * 0.5).max(0.0);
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
                            if widgets::ghost_button(ui, &ab_label, Some(Icon::Repeat), op)
                                .on_hover_text(app.t(
                                    "Tap once for A, again for B, once more to clear.",
                                    "按一次设 A，再按设 B，再按关闭。",
                                ))
                                .clicked()
                            {
                                *toggle_ab = true;
                            }
                            if widgets::ghost_button(ui, &stop_label, Some(Icon::Pause), op)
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
                            if widgets::ghost_button(ui, &compact_ab, Some(Icon::Repeat), op)
                                .on_hover_text(ab_label.as_str())
                                .clicked()
                            {
                                *toggle_ab = true;
                            }
                            if widgets::ghost_button(ui, &compact_stop, Some(Icon::Pause), op)
                                .on_hover_text(stop_label.as_str())
                                .clicked()
                            {
                                *toggle_stop_after = true;
                            }
                            if widgets::ghost_button(
                                ui,
                                app.t("EQ", "均衡"),
                                Some(Icon::Gauge),
                                op,
                            )
                            .on_hover_text(app.t("Equalizer", "均衡器"))
                            .clicked()
                            {
                                *open_eq = true;
                            }
                        } else {
                            if icons::icon_button(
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
                            )
                            .clicked()
                            {
                                *toggle_ab = true;
                            }
                            if icons::icon_button(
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

            ui.allocate_ui_with_layout(
                Vec2::new(transport_w, row_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_min_size(Vec2::new(transport_w, row_h));
                    ui.spacing_mut().item_spacing.x = spacing;
                    if icons::icon_button(
                        ui,
                        Icon::Shuffle,
                        edge_size,
                        if app.shuffle {
                            app.palette.accent
                        } else {
                            with_alpha(ink, 150)
                        },
                        with_alpha(ink, 18),
                        app.t("Shuffle", "随机"),
                    )
                    .clicked()
                    {
                        *toggle_shuffle = true;
                    }
                    if icons::icon_button(
                        ui,
                        Icon::Prev,
                        skip_size,
                        ink,
                        with_alpha(ink, 18),
                        app.t("Previous", "上一首"),
                    )
                    .clicked()
                    {
                        *prev = true;
                    }
                    if widgets::play_button(ui, play_size, app.playing, &app.palette).clicked() {
                        *toggle_play = true;
                    }
                    if icons::icon_button(
                        ui,
                        Icon::Next,
                        skip_size,
                        ink,
                        with_alpha(ink, 18),
                        app.t("Next", "下一首"),
                    )
                    .clicked()
                    {
                        *next = true;
                    }
                    let repeat_icon = if app.repeat == RepeatMode::One {
                        Icon::RepeatOne
                    } else {
                        Icon::Repeat
                    };
                    if icons::icon_button(
                        ui,
                        repeat_icon,
                        edge_size,
                        if app.repeat != RepeatMode::Off {
                            app.palette.accent
                        } else {
                            with_alpha(ink, 150)
                        },
                        with_alpha(ink, 18),
                        app.t("Repeat", "循环"),
                    )
                    .clicked()
                    {
                        *cycle_repeat = true;
                    }
                },
            );

            ui.allocate_ui_with_layout(
                    Vec2::new(side_w, row_h),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        ui.set_min_size(Vec2::new(side_w, row_h));
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if full {
                            if widgets::ghost_button(ui, &speed_label, Some(Icon::Gauge), op)
                                .clicked()
                            {
                                *open_speed = true;
                            }
                            if widgets::ghost_button(
                                ui,
                                app.t("Tags", "标签"),
                                Some(Icon::Tag),
                                op,
                            )
                            .clicked()
                            {
                                *open_tags = true;
                            }
                            if widgets::ghost_button(
                                ui,
                                &desktop_label,
                                Some(Icon::DesktopLyrics),
                                op,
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
                            if widgets::ghost_button(ui, &compact_speed, Some(Icon::Gauge), op)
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
                            if widgets::ghost_button(
                                ui,
                                &compact_desktop,
                                Some(Icon::DesktopLyrics),
                                op,
                            )
                            .on_hover_text(desktop_label)
                            .clicked()
                            {
                                *toggle_desktop = true;
                            }
                            if widgets::ghost_button(
                                ui,
                                app.t("Sleep", "定时"),
                                Some(Icon::Clock),
                                op,
                            )
                            .on_hover_text(app.t("Sleep timer", "睡眠定时"))
                            .clicked()
                            {
                                *open_sleep = true;
                            }
                        } else {
                            if icons::icon_button(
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
                            if icons::icon_button(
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
