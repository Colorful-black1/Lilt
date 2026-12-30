//! "Phone library" page: LAN discovery/pairing plus a read-only view of the
//! connected phone's songs, albums, artists, playlists, favorites, recent
//! plays and leaderboard.

use crate::app::LiltApp;
use crate::icons::Icon;
use crate::lan::{LanStatus, RemotePlaylist, RemoteSong, RemoteSongState};
use crate::model::{format_date, format_duration};
use crate::theme::{with_alpha, Palette};
use crate::ui::common::page_header;
use crate::widgets;
use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke, Ui, Vec2};
use std::collections::{BTreeMap, HashMap, HashSet};

pub fn phone_library_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    if app.lan.ui.library.is_some() {
        connected_page(app, ui, palette);
    } else {
        connect_page(app, ui, palette);
    }
}

fn status_label(app: &LiltApp, status: LanStatus) -> String {
    match status {
        LanStatus::Disconnected => app.t("Not connected", "未连接").to_owned(),
        LanStatus::Connecting => app.t("Connecting…", "正在连接…").to_owned(),
        LanStatus::Connected => app.t("Connected", "已连接").to_owned(),
        LanStatus::Reconnecting => app.t("Reconnecting…", "正在重连…").to_owned(),
        LanStatus::Offline => app.t("Offline", "已离线").to_owned(),
    }
}

fn connect_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    page_header(
        app,
        ui,
        palette,
        app.t("Phone library", "手机曲库"),
        app.t(
            "Play the music on your Android phone through Lilt on this computer, over the same Wi-Fi or phone hotspot.",
            "在同一 Wi-Fi 或手机热点下，直接播放安卓手机里的 Lilt 曲库。",
        ),
        |_app, _ui| {},
    );
    let status = app.lan.ui.status;
    let paired = app.lan.ui.paired.clone();
    let error = app.lan.ui.error.clone();
    let phones = app.lan.ui.phones.clone();
    let discovering = app.lan.ui.discovering;
    let pending = app.lan.outbox_count();

    if let Some(phone) = paired.clone() {
        egui::Frame::NONE
            .fill(palette.surface)
            .stroke(Stroke::new(1.0, palette.border))
            .corner_radius(12.0)
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(app.t("Paired phone", "已配对手机"))
                                .size(11.5)
                                .color(palette.muted),
                        );
                        ui.label(
                            RichText::new(&phone.phone_name)
                                .size(15.0)
                                .strong()
                                .color(palette.text),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::ghost_button(ui, app.t("Unpair", "解除配对"), None, palette)
                            .clicked()
                        {
                            app.lan.unpair();
                            app.lan_pair_target = None;
                            app.lan_pair_code.clear();
                        }
                        let busy =
                            matches!(status, LanStatus::Connecting | LanStatus::Reconnecting);
                        if widgets::primary_button(
                            ui,
                            if busy {
                                app.t("Connecting…", "正在连接…")
                            } else if status == LanStatus::Connected {
                                app.t("Connected", "已连接")
                            } else {
                                app.t("Reconnect", "重新连接")
                            },
                            if busy { None } else { Some(Icon::Link) },
                            palette,
                        )
                        .clicked()
                            && !busy
                            && status != LanStatus::Connected
                        {
                            app.lan.reconnect_now();
                        }
                    });
                });
            });
        ui.add_space(8.0);
        if pending > 0 {
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    pending,
                    app.t(
                        "playback events are waiting to sync to the phone",
                        "条播放记录等待同步到手机"
                    )
                ))
                .size(11.5)
                .color(palette.muted),
            );
        }
    }

    if matches!(status, LanStatus::Connecting | LanStatus::Reconnecting) {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(
                RichText::new(if status == LanStatus::Reconnecting {
                    app.t("Reconnecting to the phone…", "正在重新连接手机…")
                } else {
                    app.t("Connecting to the phone…", "正在连接手机…")
                })
                .size(13.0)
                .color(palette.text),
            );
        });
    }
    if let Some(error) = error {
        ui.add_space(8.0);
        egui::Frame::NONE
            .fill(Color32::from_rgb(58, 28, 30))
            .corner_radius(10.0)
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(error)
                        .size(12.0)
                        .color(Color32::from_rgb(255, 190, 190)),
                );
            });
    }

    ui.add_space(16.0);
    ui.horizontal(|ui| {
        widgets::section_label(ui, app.t("Find a phone", "查找手机"), palette);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = if discovering {
                app.t("Searching…", "正在查找…")
            } else {
                app.t("Find phone", "查找手机")
            };
            if widgets::primary_button(ui, label, Some(Icon::Refresh), palette).clicked()
                && !discovering
            {
                app.lan.start_discovery();
            }
        });
    });
    ui.label(
        RichText::new(app.t(
            "On the phone open Settings → Connect to computer → Start sharing. Both devices must be on the same local network.",
            "在手机打开 设置 → 连接电脑 → 开启共享。电脑和手机需要处于同一个局域网（家庭 Wi-Fi 或手机热点均可）。",
        ))
        .size(12.0)
        .color(palette.muted),
    );
    ui.add_space(8.0);

    if phones.is_empty() {
        egui::Frame::NONE
            .fill(palette.surface)
            .stroke(Stroke::new(1.0, palette.border))
            .corner_radius(12.0)
            .inner_margin(egui::Margin::symmetric(18, 22))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(if discovering {
                            app.t("Looking for Lilt phones on this network…", "正在查找局域网内开启了共享的手机…")
                        } else {
                            app.t("No phones found yet", "还没有发现手机")
                        })
                        .size(14.0)
                        .color(palette.text),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(app.t(
                            "If Windows Firewall asks, allow Lilt on private networks. Guest Wi-Fi or router client isolation blocks phone sharing.",
                            "首次使用如 Windows 防火墙询问，请允许 Lilt 访问网络。访客 Wi-Fi 或路由器“AP 隔离”会阻止手机共享。",
                        ))
                        .size(11.5)
                        .color(palette.muted),
                    );
                });
            });
        return;
    }

    let mut connect_request: Option<(RemotePhoneView, String)> = None;
    egui::ScrollArea::vertical()
        .id_salt("lan_phones_scroll")
        .max_height(ui.available_height())
        .show(ui, |ui| {
            for phone in phones {
                let selected = app
                    .lan_pair_target
                    .as_ref()
                    .is_some_and(|target| target.phone_id == phone.phone_id);
                egui::Frame::NONE
                    .fill(palette.surface)
                    .stroke(Stroke::new(
                        1.0,
                        if selected {
                            palette.accent
                        } else {
                            palette.border
                        },
                    ))
                    .corner_radius(12.0)
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (art, _) =
                                ui.allocate_exact_size(Vec2::splat(42.0), egui::Sense::hover());
                            widgets::draw_cover(ui.painter(), art, &phone.phone_name, palette);
                            ui.add_space(8.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&phone.phone_name)
                                        .size(14.5)
                                        .strong()
                                        .color(palette.text),
                                );
                                ui.label(
                                    RichText::new(format!("{}:{}", phone.host, phone.port))
                                        .size(11.0)
                                        .color(palette.muted),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if selected {
                                    if widgets::ghost_button(
                                        ui,
                                        app.t("Cancel", "取消"),
                                        None,
                                        palette,
                                    )
                                    .clicked()
                                    {
                                        app.lan_pair_target = None;
                                        app.lan_pair_code.clear();
                                    }
                                } else if widgets::primary_button(
                                    ui,
                                    app.t("Pair", "配对"),
                                    Some(Icon::Link),
                                    palette,
                                )
                                .clicked()
                                {
                                    app.lan_pair_target = Some(phone.clone());
                                    app.lan_pair_code.clear();
                                }
                            });
                        });
                        if selected {
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(app.t(
                                        "Enter the 6-digit matching code shown on the phone:",
                                        "输入手机上显示的 6 位匹配码：",
                                    ))
                                    .size(12.0)
                                    .color(palette.muted),
                                );
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.lan_pair_code)
                                        .char_limit(6)
                                        .desired_width(86.0)
                                        .font(FontId::monospace(16.0)),
                                );
                                if widgets::primary_button(
                                    ui,
                                    app.t("Connect", "连接"),
                                    Some(Icon::Link),
                                    palette,
                                )
                                .clicked()
                                {
                                    connect_request = Some((
                                        RemotePhoneView {
                                            phone_id: phone.phone_id.clone(),
                                            phone_name: phone.phone_name.clone(),
                                            host: phone.host.clone(),
                                            port: phone.port,
                                        },
                                        app.lan_pair_code.clone(),
                                    ));
                                }
                            });
                        }
                    });
                ui.add_space(8.0);
            }
        });
    if let Some((phone, code)) = connect_request {
        app.lan.pair(
            crate::lan::DiscoveredPhone {
                phone_id: phone.phone_id,
                phone_name: phone.phone_name,
                host: phone.host,
                port: phone.port,
            },
            code,
        );
    }
}

struct RemotePhoneView {
    phone_id: String,
    phone_name: String,
    host: String,
    port: u16,
}

fn connected_page(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    let snapshot = app.lan.ui.library.clone().unwrap_or_default();
    let stats_snapshot = app.lan.ui.stats.clone().unwrap_or_default();
    let status = app.lan.ui.status;
    let error = app.lan.ui.error.clone();
    let sync_error = app.lan.ui.sync_error.clone();
    let pending = app.lan.outbox_count();
    let mut phone_name = snapshot.phone_name.clone();
    if phone_name.trim().is_empty() {
        phone_name = app
            .lan
            .ui
            .session
            .as_ref()
            .map(|session| session.phone_name.clone())
            .or_else(|| {
                app.lan
                    .ui
                    .paired
                    .as_ref()
                    .map(|phone| phone.phone_name.clone())
            })
            .unwrap_or_else(|| "Android".to_owned());
    }
    let state_map: HashMap<u64, RemoteSongState> = stats_snapshot
        .states
        .iter()
        .cloned()
        .map(|state| (state.id, state))
        .collect();
    let history_latest: HashMap<u64, u64> =
        stats_snapshot
            .history
            .iter()
            .fold(HashMap::new(), |mut acc, entry| {
                acc.entry(entry.id).or_insert(entry.played_at);
                acc
            });
    let connected = status == LanStatus::Connected;
    let subtitle = format!(
        "{}  ·  {}  ·  {}",
        phone_name,
        status_label(app, status),
        format!("{} {}", snapshot.songs.len(), app.t("songs", "首歌曲"))
    );
    page_header(
        app,
        ui,
        palette,
        &app.t("Phone library", "手机曲库"),
        &subtitle,
        |app, ui| {
            if status != LanStatus::Connected {
                if widgets::primary_button(
                    ui,
                    app.t("Reconnect", "重新连接"),
                    Some(Icon::Refresh),
                    palette,
                )
                .clicked()
                {
                    app.lan.reconnect_now();
                }
            }
            if widgets::ghost_button(ui, app.t("Disconnect", "断开"), None, palette).clicked() {
                app.lan.disconnect();
                app.lan_pair_target = None;
                return;
            }
            if widgets::ghost_button(ui, app.t("Unpair", "解除配对"), None, palette).clicked() {
                app.lan.unpair();
                app.lan_pair_target = None;
            }
        },
    );

    if !connected {
        let message = error.clone().unwrap_or_else(|| {
            if status == LanStatus::Reconnecting {
                app.t(
                    "Connection lost. Cached songs can still play; trying to reconnect.",
                    "连接已断开，已缓存的歌曲仍可播放，正在尝试重连。",
                )
                .to_owned()
            } else {
                app.t(
                    "The phone stopped sharing. Start sharing on the phone, then tap Reconnect.",
                    "手机已停止共享。请在手机上重新开启共享，再点击“重新连接”。",
                )
                .to_owned()
            }
        });
        egui::Frame::NONE
            .fill(Color32::from_rgb(58, 46, 24))
            .corner_radius(10.0)
            .inner_margin(egui::Margin::symmetric(14, 9))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(message)
                        .size(12.0)
                        .color(Color32::from_rgb(255, 220, 150)),
                );
            });
        ui.add_space(8.0);
    }
    if let Some(error) = sync_error {
        ui.label(
            RichText::new(format!("{}: {error}", app.t("Sync issue", "同步提示")))
                .size(11.5)
                .color(palette.muted),
        );
    }
    if pending > 0 {
        ui.label(
            RichText::new(format!(
                "{} {}",
                pending,
                app.t(
                    "playback events waiting to sync to the phone",
                    "条播放记录等待同步到手机"
                )
            ))
            .size(11.5)
            .color(palette.muted),
        );
    }
    ui.label(
        RichText::new(app.t(
            "Read-only phone library · play counts, recently played and listening time are recorded on the phone",
            "手机曲库只读 · 播放次数、最近播放与听歌时长由手机端统计",
        ))
        .size(11.0)
        .color(palette.faint),
    );
    ui.add_space(8.0);

    // Tabs + search + refresh.
    let tabs = [
        app.t("Songs", "歌曲").to_owned(),
        app.t("Albums", "专辑").to_owned(),
        app.t("Artists", "歌手").to_owned(),
        app.t("Playlists", "歌单").to_owned(),
        app.t("Favorites", "收藏").to_owned(),
        app.t("Recently played", "最近播放").to_owned(),
        app.t("Leaderboard", "排行榜").to_owned(),
    ];
    let mut changed_tab = false;
    ui.horizontal_wrapped(|ui| {
        for (index, label) in tabs.iter().enumerate() {
            if widgets::chip(ui, label, app.lan_tab == index, palette).clicked() {
                app.lan_tab = index;
                app.lan_playlist_view = None;
                app.lan_album_view = None;
                app.lan_artist_view = None;
                changed_tab = true;
            }
        }
    });
    let _ = changed_tab;
    ui.add_space(6.0);
    let search_hint = app
        .t("Search this phone's library", "搜索手机曲库")
        .to_owned();
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.lan_query)
                .hint_text(search_hint)
                .desired_width(240.0),
        );
        if !app.lan_query.is_empty()
            && widgets::text_button(ui, app.t("Clear", "清空"), palette, false).clicked()
        {
            app.lan_query.clear();
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if app.lan.ui.loading_library {
                ui.spinner();
            }
        });
    });
    ui.add_space(8.0);

    let query = app.lan_query.trim().to_lowercase();
    let matches = |song: &RemoteSong| -> bool {
        if query.is_empty() {
            return true;
        }
        song.display_title().to_lowercase().contains(&query)
            || song.display_artist().to_lowercase().contains(&query)
            || song.album.to_lowercase().contains(&query)
    };
    let mut play_request: Option<(Vec<RemoteSong>, usize, String)> = None;
    let mut play_next_request: Option<RemoteSong> = None;
    let mut navigate_playlist: Option<Option<u64>> = None;
    let mut navigate_album: Option<Option<String>> = None;
    let mut navigate_artist: Option<Option<String>> = None;

    egui::ScrollArea::vertical()
        .id_salt("lan_library_scroll")
        .max_height(ui.available_height().max(160.0))
        .auto_shrink([false, false])
        .show(ui, |ui| match app.lan_tab {
            0 => {
                let mut songs: Vec<RemoteSong> = snapshot
                    .songs
                    .iter()
                    .filter(|song| matches(song))
                    .cloned()
                    .collect();
                songs.sort_by(|a, b| {
                    a.display_title()
                        .to_lowercase()
                        .cmp(&b.display_title().to_lowercase())
                });
                if play_all_row(
                    ui,
                    palette,
                    &format!("{} · {}", app.t("Songs", "歌曲"), songs.len()),
                    !songs.is_empty(),
                    app.t("Play all", "全部播放"),
                ) {
                    play_request = Some((
                        songs.clone(),
                        0,
                        app.t("Phone songs", "手机歌曲").to_owned(),
                    ));
                }
                song_rows(
                    app,
                    ui,
                    palette,
                    &songs,
                    &songs,
                    None,
                    &state_map,
                    &history_latest,
                    &mut play_request,
                    &mut play_next_request,
                    connected,
                );
            }
            1 => {
                if let Some(album) = app.lan_album_view.clone() {
                    if widgets::ghost_button(
                        ui,
                        app.t("Back to albums", "返回专辑"),
                        Some(Icon::ChevronLeft),
                        palette,
                    )
                    .clicked()
                    {
                        navigate_album = Some(None);
                    }
                    let mut songs: Vec<RemoteSong> = snapshot
                        .songs
                        .iter()
                        .filter(|song| song.album == album && matches(song))
                        .cloned()
                        .collect();
                    songs.sort_by(|a, b| {
                        a.track.cmp(&b.track).then_with(|| {
                            a.display_title()
                                .to_lowercase()
                                .cmp(&b.display_title().to_lowercase())
                        })
                    });
                    if play_all_row(
                        ui,
                        palette,
                        &format!("{album} · {}", songs.len()),
                        !songs.is_empty(),
                        app.t("Play album", "播放专辑"),
                    ) {
                        play_request = Some((songs.clone(), 0, album.clone()));
                    }
                    song_rows(
                        app,
                        ui,
                        palette,
                        &songs,
                        &songs,
                        None,
                        &state_map,
                        &history_latest,
                        &mut play_request,
                        &mut play_next_request,
                        connected,
                    );
                } else {
                    let mut groups: BTreeMap<String, Vec<RemoteSong>> = BTreeMap::new();
                    for song in snapshot.songs.iter().filter(|song| matches(song)) {
                        let album = if song.album.trim().is_empty() {
                            app.t("Unknown album", "未知专辑").to_owned()
                        } else {
                            song.album.clone()
                        };
                        groups.entry(album).or_default().push(song.clone());
                    }
                    if groups.is_empty() {
                        widgets::empty_state(
                            ui,
                            Icon::Disc,
                            &app.t("No albums", "没有专辑"),
                            "",
                            palette,
                        );
                    }
                    for (album, songs) in groups {
                        let subtitle = format!(
                            "{} · {} {}",
                            songs.first().map(RemoteSong::display_artist).unwrap_or(""),
                            songs.len(),
                            app.t("songs", "首")
                        );
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&album)
                                        .size(13.5)
                                        .strong()
                                        .color(palette.text),
                                );
                                ui.label(RichText::new(subtitle).size(11.0).color(palette.muted));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if widgets::primary_button(
                                    ui,
                                    app.t("Play", "播放"),
                                    Some(Icon::Play),
                                    palette,
                                )
                                .clicked()
                                {
                                    play_request = Some((songs.clone(), 0, album.clone()));
                                }
                                if widgets::ghost_button(ui, app.t("Open", "查看"), None, palette)
                                    .clicked()
                                {
                                    navigate_album = Some(Some(album.clone()));
                                }
                            });
                        });
                        widgets::divider(ui, palette);
                    }
                }
            }
            2 => {
                if let Some(artist) = app.lan_artist_view.clone() {
                    if widgets::ghost_button(
                        ui,
                        app.t("Back to artists", "返回歌手"),
                        Some(Icon::ChevronLeft),
                        palette,
                    )
                    .clicked()
                    {
                        navigate_artist = Some(None);
                    }
                    let mut songs: Vec<RemoteSong> = snapshot
                        .songs
                        .iter()
                        .filter(|song| song.display_artist() == artist && matches(song))
                        .cloned()
                        .collect();
                    songs.sort_by(|a, b| {
                        a.album
                            .to_lowercase()
                            .cmp(&b.album.to_lowercase())
                            .then_with(|| a.track.cmp(&b.track))
                    });
                    if play_all_row(
                        ui,
                        palette,
                        &format!("{artist} · {}", songs.len()),
                        !songs.is_empty(),
                        app.t("Play artist", "播放歌手"),
                    ) {
                        play_request = Some((songs.clone(), 0, artist.clone()));
                    }
                    song_rows(
                        app,
                        ui,
                        palette,
                        &songs,
                        &songs,
                        None,
                        &state_map,
                        &history_latest,
                        &mut play_request,
                        &mut play_next_request,
                        connected,
                    );
                } else {
                    let mut groups: BTreeMap<String, Vec<RemoteSong>> = BTreeMap::new();
                    for song in snapshot.songs.iter().filter(|song| matches(song)) {
                        groups
                            .entry(song.display_artist().to_owned())
                            .or_default()
                            .push(song.clone());
                    }
                    if groups.is_empty() {
                        widgets::empty_state(
                            ui,
                            Icon::Sparkle,
                            &app.t("No artists", "没有歌手"),
                            "",
                            palette,
                        );
                    }
                    for (artist, songs) in groups {
                        let subtitle = format!("{} {}", songs.len(), app.t("songs", "首歌曲"));
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&artist)
                                        .size(13.5)
                                        .strong()
                                        .color(palette.text),
                                );
                                ui.label(RichText::new(subtitle).size(11.0).color(palette.muted));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if widgets::primary_button(
                                    ui,
                                    app.t("Play", "播放"),
                                    Some(Icon::Play),
                                    palette,
                                )
                                .clicked()
                                {
                                    play_request = Some((songs.clone(), 0, artist.clone()));
                                }
                                if widgets::ghost_button(ui, app.t("Open", "查看"), None, palette)
                                    .clicked()
                                {
                                    navigate_artist = Some(Some(artist.clone()));
                                }
                            });
                        });
                        widgets::divider(ui, palette);
                    }
                }
            }
            3 => {
                if let Some(playlist_id) = app.lan_playlist_view {
                    let playlist = snapshot
                        .playlists
                        .iter()
                        .find(|playlist| playlist.id == playlist_id);
                    if widgets::ghost_button(
                        ui,
                        app.t("Back to playlists", "返回歌单"),
                        Some(Icon::ChevronLeft),
                        palette,
                    )
                    .clicked()
                    {
                        navigate_playlist = Some(None);
                    }
                    if let Some(playlist) = playlist {
                        let songs = playlist_songs(&snapshot, playlist, matches);
                        if play_all_row(
                            ui,
                            palette,
                            &format!("{} · {}", playlist.name, songs.len()),
                            !songs.is_empty(),
                            app.t("Play playlist", "播放歌单"),
                        ) {
                            play_request = Some((songs.clone(), 0, playlist.name.clone()));
                        }
                        song_rows(
                            app,
                            ui,
                            palette,
                            &songs,
                            &songs,
                            None,
                            &state_map,
                            &history_latest,
                            &mut play_request,
                            &mut play_next_request,
                            connected,
                        );
                    }
                } else {
                    if snapshot.playlists.is_empty() {
                        widgets::empty_state(
                            ui,
                            Icon::List,
                            &app.t("No playlists", "没有歌单"),
                            "",
                            palette,
                        );
                    }
                    for playlist in snapshot.playlists.iter().filter(|playlist| {
                        query.is_empty() || playlist.name.to_lowercase().contains(&query)
                    }) {
                        let songs = playlist_songs(&snapshot, playlist, |_| true);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&playlist.name)
                                        .size(13.5)
                                        .strong()
                                        .color(palette.text),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        songs.len(),
                                        app.t("songs", "首歌曲")
                                    ))
                                    .size(11.0)
                                    .color(palette.muted),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if widgets::primary_button(
                                    ui,
                                    app.t("Play", "播放"),
                                    Some(Icon::Play),
                                    palette,
                                )
                                .clicked()
                                    && !songs.is_empty()
                                {
                                    play_request = Some((songs.clone(), 0, playlist.name.clone()));
                                }
                                if widgets::ghost_button(ui, app.t("Open", "查看"), None, palette)
                                    .clicked()
                                {
                                    navigate_playlist = Some(Some(playlist.id));
                                }
                            });
                        });
                        widgets::divider(ui, palette);
                    }
                }
            }
            4 => {
                let mut songs: Vec<RemoteSong> = snapshot
                    .songs
                    .iter()
                    .filter(|song| matches(song))
                    .filter(|song| {
                        state_map
                            .get(&song.id)
                            .map(|state| state.favorite)
                            .unwrap_or(song.favorite)
                    })
                    .cloned()
                    .collect();
                songs.sort_by_key(|song| {
                    std::cmp::Reverse(
                        state_map
                            .get(&song.id)
                            .map(|state| state.favorite_at)
                            .unwrap_or(song.favorite_at),
                    )
                });
                if play_all_row(
                    ui,
                    palette,
                    &format!("{} · {}", app.t("Favorites", "收藏"), songs.len()),
                    !songs.is_empty(),
                    app.t("Play all", "全部播放"),
                ) {
                    play_request = Some((
                        songs.clone(),
                        0,
                        app.t("Phone favorites", "手机收藏").to_owned(),
                    ));
                }
                song_rows(
                    app,
                    ui,
                    palette,
                    &songs,
                    &songs,
                    None,
                    &state_map,
                    &history_latest,
                    &mut play_request,
                    &mut play_next_request,
                    connected,
                );
            }
            5 => {
                let songs = recent_songs(&snapshot, &stats_snapshot, matches);
                if play_all_row(
                    ui,
                    palette,
                    &format!("{} · {}", app.t("Recently played", "最近播放"), songs.len()),
                    !songs.is_empty(),
                    app.t("Play all", "全部播放"),
                ) {
                    play_request = Some((
                        songs.clone(),
                        0,
                        app.t("Phone recently played", "手机最近播放").to_owned(),
                    ));
                }
                song_rows(
                    app,
                    ui,
                    palette,
                    &songs,
                    &songs,
                    None,
                    &state_map,
                    &history_latest,
                    &mut play_request,
                    &mut play_next_request,
                    connected,
                );
            }
            _ => {
                let mut songs: Vec<RemoteSong> = snapshot
                    .songs
                    .iter()
                    .filter(|song| matches(song))
                    .filter(|song| {
                        state_map
                            .get(&song.id)
                            .map(|state| state.play_count)
                            .unwrap_or(song.play_count)
                            > 0
                    })
                    .cloned()
                    .collect();
                songs.sort_by(|a, b| {
                    let count = |song: &RemoteSong| {
                        state_map
                            .get(&song.id)
                            .map(|state| state.play_count)
                            .unwrap_or(song.play_count)
                    };
                    count(b).cmp(&count(a)).then_with(|| {
                        a.display_title()
                            .to_lowercase()
                            .cmp(&b.display_title().to_lowercase())
                    })
                });
                if play_all_row(
                    ui,
                    palette,
                    &format!("{} · {}", app.t("Leaderboard", "排行榜"), songs.len()),
                    !songs.is_empty(),
                    app.t("Play all", "全部播放"),
                ) {
                    play_request = Some((
                        songs.clone(),
                        0,
                        app.t("Phone leaderboard", "手机排行榜").to_owned(),
                    ));
                }
                song_rows(
                    app,
                    ui,
                    palette,
                    &songs,
                    &songs,
                    Some(&state_map),
                    &state_map,
                    &history_latest,
                    &mut play_request,
                    &mut play_next_request,
                    connected,
                );
            }
        });

    if let Some(playlist) = navigate_playlist {
        app.lan_playlist_view = playlist;
    }
    if let Some(album) = navigate_album {
        app.lan_album_view = album;
    }
    if let Some(artist) = navigate_artist {
        app.lan_artist_view = artist;
    }
    if let Some((list, index, name)) = play_request {
        if !app.lan.is_connected() {
            app.notify(
                app.t(
                    "Reconnect the phone to start this song",
                    "请先重新连接手机再播放",
                )
                .to_owned(),
            );
        } else {
            app.play_remote_songs(list, index, &name);
        }
    }
    if let Some(remote) = play_next_request {
        app.remote_play_next(&remote);
    }
}

fn playlist_songs(
    snapshot: &crate::lan::LibrarySnapshot,
    playlist: &RemotePlaylist,
    matches: impl Fn(&RemoteSong) -> bool,
) -> Vec<RemoteSong> {
    let lookup: HashMap<u64, &RemoteSong> =
        snapshot.songs.iter().map(|song| (song.id, song)).collect();
    playlist
        .song_ids
        .iter()
        .filter_map(|id| lookup.get(id).copied())
        .filter(|song| matches(song))
        .cloned()
        .collect()
}

fn recent_songs(
    snapshot: &crate::lan::LibrarySnapshot,
    stats: &crate::lan::StatsSnapshot,
    matches: impl Fn(&RemoteSong) -> bool,
) -> Vec<RemoteSong> {
    let lookup: HashMap<u64, &RemoteSong> =
        snapshot.songs.iter().map(|song| (song.id, song)).collect();
    let mut seen = HashSet::new();
    let mut entries: Vec<(u64, u64)> = stats
        .history
        .iter()
        .map(|entry| (entry.id, entry.played_at))
        .collect();
    entries.sort_by_key(|(_, played_at)| std::cmp::Reverse(*played_at));
    entries
        .into_iter()
        .filter(|(id, _)| seen.insert(*id))
        .filter_map(|(id, _)| lookup.get(&id).copied())
        .filter(|song| matches(song))
        .cloned()
        .collect()
}

fn play_all_row(ui: &mut Ui, palette: &Palette, label: &str, enabled: bool, button: &str) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.0).color(palette.muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if enabled && widgets::primary_button(ui, button, Some(Icon::Play), palette).clicked() {
                clicked = true;
            }
        });
    });
    ui.add_space(4.0);
    clicked
}

#[allow(clippy::too_many_arguments)]
fn song_rows(
    app: &mut LiltApp,
    ui: &mut Ui,
    palette: &Palette,
    rows: &[RemoteSong],
    play_list: &[RemoteSong],
    show_plays: Option<&HashMap<u64, RemoteSongState>>,
    _state_map: &HashMap<u64, RemoteSongState>,
    history_latest: &HashMap<u64, u64>,
    play_request: &mut Option<(Vec<RemoteSong>, usize, String)>,
    play_next_request: &mut Option<RemoteSong>,
    connected: bool,
) {
    if rows.is_empty() {
        widgets::empty_state(
            ui,
            Icon::Music,
            app.t("Nothing here", "这里还没有歌曲"),
            app.t(
                "Try another tab or clear the search.",
                "试试其他分类或清空搜索。",
            ),
            palette,
        );
        return;
    }
    for song in rows {
        let duration = format_duration(song.duration_secs());
        let playing = app
            .current_key
            .as_deref()
            .and_then(|key| app.remote_media_id(key))
            == Some(song.id)
            && app.is_remote_key(app.current_key.as_deref().unwrap_or(""));
        let pending = app.lan.ui.downloads.get(&song.id);
        let loading_current = app.lan_pending_media == Some(song.id);
        egui::Frame::NONE
            .fill(if playing {
                with_alpha(palette.accent, 16)
            } else {
                Color32::TRANSPARENT
            })
            .corner_radius(8.0)
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (art, _) = ui.allocate_exact_size(Vec2::splat(36.0), egui::Sense::hover());
                    widgets::draw_cover(ui.painter(), art, &song.album, palette);
                    let buttons_w = 156.0;
                    let text_w = (ui.available_width() - buttons_w).max(120.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(text_w, 36.0),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(song.display_title())
                                        .size(12.5)
                                        .strong()
                                        .color(if playing {
                                            palette.accent
                                        } else {
                                            palette.text
                                        }),
                                )
                                .truncate(),
                            );
                            let mut detail =
                                format!("{}  ·  {}", song.display_artist(), song.album);
                            if let Some(states) = show_plays {
                                detail = format!(
                                    "{}  ·  {} {}  ·  {}",
                                    song.display_artist(),
                                    states
                                        .get(&song.id)
                                        .map(|s| s.play_count)
                                        .unwrap_or(song.play_count),
                                    app.t("plays", "次播放"),
                                    song.album
                                );
                            } else if let Some(played_at) = history_latest.get(&song.id) {
                                if app.lan_tab == 5 {
                                    detail = format!(
                                        "{}  ·  {}",
                                        song.display_artist(),
                                        format_date(Some(played_at / 1000))
                                    );
                                }
                            }
                            ui.add(
                                egui::Label::new(
                                    RichText::new(detail).size(10.5).color(palette.muted),
                                )
                                .truncate(),
                            );
                        },
                    );
                    let pending_text = if loading_current || pending.is_some() {
                        let received = pending.map(|p| p.received).unwrap_or(0);
                        let total = pending.and_then(|p| p.total).or(if song.size > 0 {
                            Some(song.size)
                        } else {
                            None
                        });
                        match total {
                            Some(total) if total > 0 => {
                                format!("{}%", (received * 100 / total).min(100))
                            }
                            _ => app.t("Loading", "读取中").to_owned(),
                        }
                    } else {
                        String::new()
                    };
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(&duration).size(10.5).color(palette.faint));
                        if connected
                            && widgets::text_button(
                                ui,
                                app.t("Play next", "下一首播放"),
                                palette,
                                false,
                            )
                            .clicked()
                        {
                            *play_next_request = Some(song.clone());
                        }
                        if connected
                            && widgets::primary_button(
                                ui,
                                app.t("Play", "播放"),
                                Some(Icon::Play),
                                palette,
                            )
                            .clicked()
                        {
                            let index = play_list
                                .iter()
                                .position(|item| item.id == song.id)
                                .unwrap_or(0);
                            *play_request = Some((
                                play_list.to_vec(),
                                index,
                                app.t("Phone library", "手机曲库").to_owned(),
                            ));
                        }
                        if !pending_text.is_empty() {
                            ui.label(RichText::new(pending_text).size(10.5).color(palette.accent));
                        }
                    });
                });
            });
    }
}
