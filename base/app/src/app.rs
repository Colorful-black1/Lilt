use crate::audio::AudioEngine;
use crate::backup;
use crate::desktop::{self, DesktopAction, DesktopIntegration, MediaInfo};
use crate::duplicates;
use crate::i18n::tr;
use crate::lan::{LanEvent, LibrarySnapshot, OutboxEvent, RemoteSong, StatsSnapshot};
use crate::library;
use crate::lyrics_fetch::{
    self, FetchCache, FetchCommand, FetchEvent, LyricsCandidate, LyricsFetcher, LyricsSearchHit,
    ProviderStatus,
};
use crate::model::*;
use crate::theme::{self, CoverPalette, Palette};
use crate::ui::companion::{CompanionAction, CompanionSnapshot, CompanionWindows};
use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant};

/// How long file-system events are collected before one background rescan.
/// Copying an album emits a burst of create/modify events over a short time.
const WATCH_DEBOUNCE: Duration = Duration::from_millis(1500);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScanTrigger {
    Manual,
    Startup,
    LibraryChanged,
}

impl ScanTrigger {
    fn is_silent(self) -> bool {
        !matches!(self, Self::Manual)
    }
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub text: String,
    pub born: Instant,
}

/// Loaded Custom-pack wallpaper: the texture is kept for the skin painter and
/// the palette is derived from the same pixels so every surface matches.
pub struct CustomTheme {
    pub texture: egui::TextureHandle,
    pub palette: Palette,
}

/// Load a wallpaper from disk, downscale it for the GPU and derive the Custom
/// palette from the same pixels. The file is copied into the data folder by
/// the settings action; this helper only reads.
pub fn load_custom_theme(ctx: &egui::Context, path: &Path) -> Option<CustomTheme> {
    let source = image::open(path).ok()?;
    let (width, height) = (source.width(), source.height());
    let scaled = if width.max(height) > 1600 {
        source.resize(1600, 1600, image::imageops::FilterType::Triangle)
    } else {
        source
    };
    let rgba = scaled.to_rgba8();
    let (width, height) = rgba.dimensions();
    let palette = theme::palette_from_wallpaper(rgba.as_raw())?;
    let color =
        egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], rgba.as_raw());
    let texture = ctx.load_texture(
        format!("custom-theme-{}", path.display()),
        color,
        egui::TextureOptions::LINEAR,
    );
    Some(CustomTheme { texture, palette })
}

#[derive(Clone, Debug)]
pub enum ConfirmAction {
    DeletePlaylist(u64),
    DeleteQueue(u64),
    ClearQueue(u64),
    RemoveLibraryRoot(String),
    RemoveExcluded(String),
    RemoveIncluded(String),
    ClearHistory,
    RestoreBackup(String),
    ResetStarter,
}

#[derive(Clone, Debug)]
pub struct TagEditorState {
    pub keys: Vec<String>,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub year: String,
    pub track: String,
    pub cover: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SleepMode {
    AfterTime,
    AfterSongs,
}

/// Per-song state of the online lyric lookup. Only the current song's entry is
/// shown; keeping the map lets a lookup finish after the user has moved on.
#[derive(Clone, Debug, PartialEq)]
pub enum LyricsStatus {
    Idle,
    Fetching,
    NotFound,
    Instrumental,
    Ambiguous(usize),
    Error(String),
}

#[derive(Clone, Debug)]
pub enum Modal {
    NewPlaylist {
        name: String,
        songs: Vec<String>,
    },
    RenamePlaylist {
        id: u64,
        name: String,
    },
    NewQueue {
        name: String,
        songs: Vec<String>,
    },
    RenameQueue {
        id: u64,
        name: String,
    },
    AddToPlaylist {
        keys: Vec<String>,
        selected: Vec<u64>,
        favorite: bool,
        new_name: String,
    },
    AddSongsToPlaylist {
        playlist_id: u64,
        query: String,
        selected: Vec<String>,
    },
    LoadQueueFromPlaylist {
        queue_id: u64,
    },
    Bookmark {
        key: String,
        note: String,
    },
    Speed {
        value: f32,
    },
    TagEditor(TagEditorState),
    LyricsEditor {
        key: String,
        text: String,
    },
    LyricsSearch {
        key: String,
        keyword: String,
        hits: Vec<LyricsSearchHit>,
        statuses: Vec<ProviderStatus>,
        selected: usize,
        preview: String,
        preview_for: Option<usize>,
        preview_error: String,
        loading: bool,
        preview_loading: bool,
        auto_preview: bool,
        preview_tries: usize,
        seq: u64,
    },
    SleepTimer {
        hours: u32,
        minutes: u32,
        songs: u32,
        mode: SleepMode,
        wait_till_end: bool,
        fade: bool,
    },
    Confirm {
        title: String,
        body: String,
        action: ConfirmAction,
    },
    DeleteSong {
        key: String,
        delete_file: bool,
    },
    QuarkLink {
        keyword: String,
        input: String,
        result: Option<crate::quark_link::QuarkLinkInfo>,
        error: String,
        copied_at: Option<std::time::Instant>,
    },
    About,
    Shortcuts,
    MissingFiles(Vec<MissingFile>),
    /// Each group is one suspected duplicate set, best copy first.
    Duplicates(Vec<Vec<Song>>),
}

#[derive(Clone, Debug)]
pub struct AlbumEntry {
    pub name: String,
    pub artist: String,
    pub songs: Vec<usize>,
    pub duration: f64,
}

#[derive(Clone, Debug)]
pub struct ArtistEntry {
    pub name: String,
    pub songs: Vec<usize>,
    pub album_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SongListKind {
    Songs,
    Favorites,
    Most,
    Recent,
    History,
}

#[derive(Clone)]
pub struct SongListCache {
    revision: u64,
    kind: SongListKind,
    sort: SortMode,
    desc: bool,
    indices: Arc<[usize]>,
    keys: Arc<[String]>,
    letters: Arc<[(char, usize)]>,
    total_duration: f64,
}

#[derive(Clone, Debug)]
pub enum ScanEvent {
    Progress(usize, String),
    Done(Vec<Song>, library::ScanStats),
    Failed(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchGroup {
    All,
    Songs,
    Albums,
    Artists,
    Folders,
    Playlists,
}

/// A running play/pause fade. The target runs these on short-lived threads
/// (`vb`/`ub`) with a 100 ms tick and integer volume steps 0…100.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FadeKind {
    In,
    Out,
}

/// Two playback markers. `a` is always set first; `b` switches the loop on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AbLoop {
    pub a: f64,
    pub b: Option<f64>,
}

#[derive(Clone, Debug)]
pub enum LanMediaFetch {
    Cover {
        media_id: u64,
        result: Result<Vec<u8>, String>,
    },
    Lyrics {
        key: String,
        result: Result<crate::lan::LyricsPayload, String>,
    },
}

#[derive(Clone, Debug)]
pub struct MissingFile {
    pub key: String,
    pub title: String,
    pub path: String,
    pub playlists: Vec<String>,
    pub queues: Vec<String>,
    pub favorite: bool,
    pub lyrics: bool,
    pub bookmarks: usize,
    pub plays: u32,
}

#[derive(Clone, Copy, Debug)]
struct PlayFade {
    started: Instant,
    duration_ms: u32,
    kind: FadeKind,
    /// Player volume when the fade began, 0…1 (`q60.E()` before the ramp).
    start_volume: f32,
}

pub struct LiltApp {
    pub state: Persisted,
    pub songs: Vec<Song>,
    /// Key -> index into `songs`, kept in sync by `rebuild_groups` so lookups
    /// from per-frame UI code are O(1) instead of scanning the whole library.
    pub song_index: HashMap<String, usize>,
    /// Bumped when display fields (tags, favorite state, play stats) change.
    song_display_rev: u64,
    song_list_cache: Option<SongListCache>,
    pub folders: FolderIndex,
    pub albums: Vec<AlbumEntry>,
    pub artists: Vec<ArtistEntry>,
    pub scan_rx: Option<Receiver<ScanEvent>>,
    pub scanning: bool,
    pub scan_seen: usize,
    pub scan_path: String,
    pub last_scan: Option<u64>,
    pub scan_error: Option<String>,
    pub scan_feedback_dismissed: bool,
    /// Automatic scans update the library without showing progress chrome.
    pub scan_silent: bool,
    scan_trigger: Option<ScanTrigger>,
    pending_scan: Option<ScanTrigger>,
    library_watcher: Option<crate::library_watch::LibraryWatcher>,
    watchers_dirty: bool,
    watch_refresh_at: Option<Instant>,

    pub page: Page,
    pub detail: Option<DetailPage>,
    pub settings_tab: SettingsTab,
    pub folder_path: Option<PathBuf>,
    pub home_tab: HomeTab,
    pub folder_layout: FolderLayout,
    pub sort: SortMode,
    pub sort_desc: bool,
    /// Favorites keep their own order; changing it never moves the library.
    pub favorite_sort: SortMode,
    pub favorite_sort_desc: bool,
    pub search: String,
    pub search_group: SearchGroup,
    search_cache: Option<(String, Vec<(u64, String)>, SearchResults)>,
    pub search_focus: bool,
    pub selected: HashSet<String>,
    pub selection_mode: bool,
    pub jump_letter: Option<char>,

    pub current_key: Option<String>,
    pub playing: bool,
    /// `k_b_fdid` / `k_b_fdod` fade currently running.
    fade: Option<PlayFade>,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub pending_next: Option<usize>,
    /// Number of consecutive "Play next" items queued right after the current
    /// track. They play in insertion order before shuffle resumes. Ephemeral
    /// like the active queue position, never part of the persisted state.
    forced_next_remaining: usize,
    pub counted_current: bool,
    listen_mark: Instant,
    listen_position: f64,
    listen_key: Option<String>,
    listen_pending: f64,
    /// Phone-library (LAN) state. Remote songs live in a runtime-only map and
    /// never enter the scanned library, backups or saved queues.
    pub lan: crate::lan::LanController,
    pub lan_songs: HashMap<String, Song>,
    pub lan_pending_media: Option<u64>,
    pub lan_play_id: Option<String>,
    pub lan_play_media: Option<u64>,
    pub lan_play_listened_ms: f64,
    pub lan_last_checkpoint: Instant,
    pub lan_lyrics_cache: HashMap<String, Option<(String, i64)>>,
    pub lan_lyrics_inflight: HashSet<String>,
    pub lan_lyrics_offset: HashMap<String, i64>,
    pub lan_remote_meta: HashMap<u64, crate::lan::RemoteSong>,
    pub lan_cover_inflight: HashSet<u64>,
    pub lan_tab: usize,
    pub lan_query: String,
    pub lan_pair_target: Option<crate::lan::DiscoveredPhone>,
    pub lan_pair_code: String,
    pub lan_playlist_view: Option<u64>,
    pub lan_album_view: Option<String>,
    pub lan_artist_view: Option<String>,
    lan_media_tx: std::sync::mpsc::Sender<LanMediaFetch>,
    lan_media_rx: std::sync::mpsc::Receiver<LanMediaFetch>,
    pub ab_loop: Option<AbLoop>,
    /// One-shot "pause at the end of the current track" flag.
    pub stop_after_current: bool,
    pub lyrics: Option<Arc<Vec<(f64, String)>>>,
    pub lyrics_for: Option<String>,
    pub lyrics_fetcher: LyricsFetcher,
    pub lyrics_fetch_cache: FetchCache,
    pub lyrics_status: HashMap<String, LyricsStatus>,
    pub lyrics_search_hits: HashMap<String, Vec<LyricsSearchHit>>,
    pub lyrics_search_seq: u64,
    pub lyrics_inflight: HashSet<String>,

    pub audio: Option<AudioEngine>,
    pub output_devices: Vec<String>,
    pub eq_shared: Arc<RwLock<EqProfile>>,
    pub active_eq: EqProfile,

    pub now_playing: bool,
    pub queue_drawer: bool,
    /// Set when the queue drawer opens so the current track can be brought
    /// into view once, without fighting the user's own scrolling afterwards.
    pub queue_scroll_to_current: bool,
    pub lyrics_open: bool,
    pub update_status: crate::update::UpdateStatus,
    pub update_rx: Option<Receiver<crate::update::UpdateStatus>>,
    pub modal: Option<Modal>,
    pub toast: Option<Toast>,

    pub palette: Palette,
    pub custom_theme: Option<CustomTheme>,
    pub theme_key: (ThemeMode, Accent, ThemePack, bool, bool),
    pub cover_cache: HashMap<String, Option<egui::TextureHandle>>,
    pub cover_palette_cache: HashMap<String, CoverPalette>,
    /// Per-track media cache for the now-playing page: avoids cloning the Song
    /// and recomputing the cover key/palette on every 60 fps frame.
    now_playing_media_key: Option<(
        Option<String>,
        u64,
        (ThemeMode, Accent, ThemePack, bool, bool),
    )>,
    now_playing_cover: Option<egui::TextureHandle>,
    pub now_playing_palette: CoverPalette,
    /// Playback-only visual clock. Frozen while paused so the drifting backdrop
    /// and spectrum do not keep requesting frames for a stationary page.
    pub visual_time: f64,
    last_logic_at: Option<Instant>,

    pub sleep_deadline: Option<Instant>,
    pub sleep_total: u64,
    pub sleep_songs_left: Option<u32>,
    pub sleep_stop_pending: bool,
    pub sleep_fade_from: Option<(Instant, f32)>,
    pub sleep_wait_till_end: bool,
    pub sleep_fade: bool,
    pub last_save: Instant,
    pub last_pos_save: Instant,
    pub last_play_pos: f64,
    pub dirty: bool,
    pub rng_state: u64,
    /// Stable shuffle order as queue indices. Mirrors Kugou's shuffle buffer:
    /// the current song is fixed first and every other queue song is shuffled
    /// once. The order stays unchanged while the queue content is unchanged.
    pub shuffle_order: Vec<usize>,
    /// Cursor of the current song in `shuffle_order`.
    pub shuffle_pos: usize,
    /// Identifies the queue content the order was built from. A new active
    /// queue or an edited queue invalidates the order.
    pub shuffle_key: Option<u64>,
    pub frame_count: u64,
    perf_enabled: bool,
    perf_frames: u32,
    perf_logic_ms: f64,
    perf_ui_ms: f64,
    perf_window_start: Instant,
    pub screenshot_started: Instant,
    pub screenshot: Option<PathBuf>,
    pub screenshot_requested: bool,
    pub screenshot_saved: bool,
    pub screenshot_done: Arc<std::sync::atomic::AtomicBool>,
    pub close_after_screenshot: bool,
    pub context_menu_song: Option<String>,
    pub scroll_to_current: bool,
    pub fallback_attempted: bool,
    pub desktop: Option<DesktopIntegration>,
    pub desktop_error: Option<String>,
    pub hotkey_error: Option<String>,
    pub media_error: Option<String>,
    pub companions: CompanionWindows,
    pub hidden_to_tray: bool,
    pub quitting: bool,
    pub was_minimized: bool,
    window_geometry_applied: bool,
    window_geometry_guard_until: Instant,
    desktop_attempts: u8,
    desktop_next_try: Instant,
    /// Hash of the page/detail/folder location, used to start the fade-through.
    page_marker: Option<u64>,
    pub page_transition_at: Option<Instant>,
    pub now_playing_since: Option<Instant>,
    was_now_playing: bool,
    main_window_hwnd: isize,
}

impl LiltApp {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>) -> Self {
        let ctx = &cc.egui_ctx;
        theme::install_fonts(ctx);
        let mut state = library::load_state();
        let system_dark = ctx.theme() == egui::Theme::Dark;
        if let Ok(pack) = std::env::var("LILT_THEME_PACK") {
            state.settings.theme_pack = match pack.as_str() {
                "genshin" => ThemePack::Genshin,
                "zzz" => ThemePack::Zzz,
                "neon" => ThemePack::Neon,
                "soft" => ThemePack::Soft,
                "custom" => ThemePack::Custom,
                _ => ThemePack::Classic,
            };
        }
        if let Ok(path) = std::env::var("LILT_CUSTOM_WALLPAPER") {
            if !path.trim().is_empty() {
                state.settings.custom_theme_image = Some(path);
                state.settings.theme_pack = ThemePack::Custom;
            }
        }
        crate::console::set_enabled(state.settings.developer_mode);
        crate::console::log(format!("Lilt {} starting", APP_VERSION));
        crate::console::log(format!("Data directory: {}", library::data_dir().display()));
        let minute = theme::local_minute_of_day();
        let daylight =
            minute >= state.settings.day_start_minutes && minute < state.settings.day_end_minutes;
        let custom_theme = state
            .settings
            .custom_theme_image
            .as_deref()
            .and_then(|path| load_custom_theme(ctx, Path::new(path)));
        let palette = if state.settings.theme_pack == ThemePack::Custom {
            custom_theme
                .as_ref()
                .map(|theme| theme.palette)
                .unwrap_or_else(|| {
                    Palette::for_pack(
                        state.settings.theme_pack,
                        state.settings.theme,
                        state.settings.accent,
                        system_dark,
                        daylight,
                    )
                })
        } else {
            Palette::for_pack(
                state.settings.theme_pack,
                state.settings.theme,
                state.settings.accent,
                system_dark,
                daylight,
            )
        };
        theme::apply_style(ctx, palette);

        if state.library_roots.is_empty() {
            library::ensure_starter_library(&mut state);
        }
        let mut active_eq = state.eq_profile(state.settings.eq_device);
        active_eq.enabled = state.settings.eq_enabled;
        let eq_shared = Arc::new(RwLock::new(active_eq.clone()));
        let theme_key = (
            state.settings.theme,
            state.settings.accent,
            state.settings.theme_pack,
            system_dark,
            daylight,
        );
        let initial_page = match std::env::var("LILT_PAGE").unwrap_or_default().as_str() {
            "settings" => Page::Settings,
            "equalizer" => Page::Equalizer,
            "queues" => Page::Queues,
            "playlists" => Page::Playlists,
            "songs" => Page::Songs,
            "favorites" => Page::Favorites,
            "phone" => Page::PhoneLibrary,
            _ => Page::Folders,
        };
        let initial_settings_tab = match std::env::var("LILT_SETTINGS_TAB")
            .unwrap_or_default()
            .as_str()
        {
            "library" => SettingsTab::Library,
            "lyrics" => SettingsTab::Lyrics,
            "desktop" => SettingsTab::Desktop,
            "data" => SettingsTab::Data,
            "about" => SettingsTab::About,
            _ => SettingsTab::General,
        };

        let saved_shuffle = state.settings.shuffle;
        let saved_repeat = state.settings.repeat;
        let (media_tx, media_rx) = std::sync::mpsc::channel();
        let mut app = Self {
            state,
            songs: Vec::new(),
            song_index: HashMap::new(),
            song_display_rev: 0,
            song_list_cache: None,
            folders: FolderIndex::default(),
            albums: Vec::new(),
            artists: Vec::new(),
            scan_rx: None,
            scanning: false,
            scan_seen: 0,
            scan_path: String::new(),
            last_scan: None,
            scan_error: None,
            scan_feedback_dismissed: false,
            scan_silent: false,
            scan_trigger: None,
            pending_scan: None,
            library_watcher: None,
            watchers_dirty: true,
            watch_refresh_at: None,
            page: initial_page,
            detail: None,
            settings_tab: initial_settings_tab,
            folder_path: None,
            home_tab: HomeTab::Folders,
            folder_layout: FolderLayout::Grid,
            sort: SortMode::Title,
            sort_desc: false,
            favorite_sort: SortMode::DateAdded,
            favorite_sort_desc: true,
            search: String::new(),
            search_group: SearchGroup::All,
            search_cache: None,
            search_focus: false,
            selected: HashSet::new(),
            selection_mode: false,
            jump_letter: None,
            current_key: None,
            playing: false,
            fade: None,
            shuffle: saved_shuffle,
            repeat: saved_repeat,
            pending_next: None,
            forced_next_remaining: 0,
            counted_current: false,
            listen_mark: Instant::now(),
            listen_position: 0.0,
            listen_key: None,
            listen_pending: 0.0,
            lan: crate::lan::LanController::new(),
            lan_songs: HashMap::new(),
            lan_pending_media: None,
            lan_play_id: None,
            lan_play_media: None,
            lan_play_listened_ms: 0.0,
            lan_last_checkpoint: Instant::now(),
            lan_lyrics_cache: HashMap::new(),
            lan_lyrics_inflight: HashSet::new(),
            lan_lyrics_offset: HashMap::new(),
            lan_remote_meta: HashMap::new(),
            lan_cover_inflight: HashSet::new(),
            lan_tab: 0,
            lan_query: String::new(),
            lan_pair_target: None,
            lan_pair_code: String::new(),
            lan_playlist_view: None,
            lan_album_view: None,
            lan_artist_view: None,
            lan_media_tx: media_tx,
            lan_media_rx: media_rx,
            ab_loop: None,
            stop_after_current: false,
            lyrics: None,
            lyrics_for: None,
            lyrics_fetcher: LyricsFetcher::new(ctx.clone()),
            lyrics_fetch_cache: FetchCache::load(),
            lyrics_status: HashMap::new(),
            lyrics_search_hits: HashMap::new(),
            lyrics_search_seq: 0,
            lyrics_inflight: HashSet::new(),
            audio: None,
            output_devices: AudioEngine::output_devices(),
            eq_shared,
            active_eq,
            now_playing: false,
            queue_drawer: false,
            queue_scroll_to_current: false,
            lyrics_open: true,
            update_status: crate::update::UpdateStatus::Idle,
            update_rx: None,
            modal: None,
            toast: None,
            palette,
            custom_theme,
            theme_key,
            cover_cache: HashMap::new(),
            cover_palette_cache: HashMap::new(),
            now_playing_media_key: None,
            now_playing_cover: None,
            now_playing_palette: theme::cover_palette("Lilt", palette.accent, true),
            visual_time: 0.0,
            last_logic_at: None,
            sleep_deadline: None,
            sleep_total: 0,
            sleep_songs_left: None,
            sleep_stop_pending: false,
            sleep_fade_from: None,
            sleep_wait_till_end: false,
            sleep_fade: false,
            last_save: Instant::now(),
            last_pos_save: Instant::now(),
            last_play_pos: 0.0,
            dirty: false,
            rng_state: seed_rng(),
            shuffle_order: Vec::new(),
            shuffle_pos: 0,
            shuffle_key: None,
            frame_count: 0,
            perf_enabled: std::env::var_os("LILT_PERF").is_some(),
            perf_frames: 0,
            perf_logic_ms: 0.0,
            perf_ui_ms: 0.0,
            perf_window_start: Instant::now(),
            screenshot_started: Instant::now(),
            screenshot,
            screenshot_requested: false,
            screenshot_saved: false,
            screenshot_done: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            close_after_screenshot: false,
            context_menu_song: None,
            scroll_to_current: false,
            fallback_attempted: false,
            desktop: None,
            desktop_error: None,
            hotkey_error: None,
            media_error: None,
            companions: CompanionWindows::new(),
            hidden_to_tray: false,
            quitting: false,
            was_minimized: false,
            window_geometry_applied: false,
            window_geometry_guard_until: Instant::now(),
            desktop_attempts: 0,
            desktop_next_try: Instant::now() + Duration::from_millis(800),
            page_marker: None,
            page_transition_at: None,
            now_playing_since: None,
            was_now_playing: false,
            main_window_hwnd: 0,
        };

        app.companions.set_saved_geometry(
            app.state.settings.desktop_lyrics_position,
            app.state.settings.desktop_lyrics_size,
            app.state.settings.mini_player_position,
            app.state.settings.mini_player_size,
        );

        app.restore_cached_library();
        if app.state.settings.scan_on_start {
            app.start_scan_with(ScanTrigger::Startup);
        } else {
            app.current_key = None;
        }
        if let Ok(start) = std::env::var("LILT_START_PAGE") {
            app.page = match start.as_str() {
                "songs" => Page::Songs,
                "favorites" => Page::Favorites,
                "albums" => Page::Albums,
                "artists" => Page::Artists,
                "playlists" => Page::Playlists,
                "queues" => Page::Queues,
                "equalizer" => Page::Equalizer,
                "settings" => Page::Settings,
                "phone" => Page::PhoneLibrary,
                "bookmarks" => Page::Bookmarks,
                "most" => Page::MostPlayed,
                "history" => Page::History,
                "recent" => Page::Recent,
                _ => Page::Folders,
            };
            if start == "now" {
                app.now_playing = true;
            }
        }
        if let Ok(code) = std::env::var("LILT_LAN_PAIR_CODE") {
            let host =
                std::env::var("LILT_LAN_PAIR_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
            app.page = Page::PhoneLibrary;
            app.lan.pair_manual(&host, 47823, &code);
        }
        app
    }

    pub fn start_update_check(&mut self) {
        if self.update_rx.is_some() {
            return;
        }
        let (tx, rx) = channel();
        self.update_status = crate::update::UpdateStatus::Checking;
        self.update_rx = Some(rx);
        std::thread::spawn(move || crate::update::start_check(tx));
    }

    fn poll_update(&mut self) {
        let Some(rx) = &self.update_rx else {
            return;
        };
        let mut finished = false;
        let mut disconnected = false;
        loop {
            match rx.try_recv() {
                Ok(status) => {
                    if status.done() {
                        finished = true;
                    }
                    self.update_status = status;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
        if finished || disconnected {
            self.update_rx = None;
        }
    }

    pub fn lang(&self) -> Language {
        self.state.settings.language
    }

    pub fn t(&self, en: &'static str, zh: &'static str) -> &'static str {
        tr(self.lang(), en, zh)
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn notify(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            born: Instant::now(),
        });
    }

    fn restore_cached_library(&mut self) {
        let Some(mut songs) = library::load_library_cache(&self.state.library_roots) else {
            return;
        };
        retain_visible_songs(&mut songs, &self.state.removed_songs);
        if songs.is_empty() {
            return;
        }
        for song in &mut songs {
            if let Some(extra) = self.state.songs.get(&song.key) {
                song.apply_extra(extra);
            }
        }
        self.songs = songs;
        self.rebuild_groups();
        let roots: Vec<PathBuf> = self
            .state
            .library_roots
            .iter()
            .map(|r| canonical_clean(&PathBuf::from(r)))
            .collect();
        self.folders = FolderIndex::build(&self.songs, &roots);
        if self.folder_path.is_none() && roots.len() == 1 {
            self.folder_path = Some(roots[0].clone());
        }
        let active_key = self
            .state
            .active_queue()
            .and_then(|queue| queue.songs.get(queue.index))
            .cloned();
        self.current_key = active_key.or_else(|| self.songs.first().map(|song| song.key.clone()));
    }

    pub fn start_scan(&mut self) {
        self.start_scan_with(ScanTrigger::Manual);
    }

    fn start_scan_with(&mut self, trigger: ScanTrigger) {
        if self.scanning {
            // Changes made while a scan is running must not be lost. Coalesce
            // them into one follow-up scan; an explicit request keeps its
            // visible feedback.
            self.pending_scan = Some(match (self.pending_scan, trigger) {
                (Some(ScanTrigger::Manual), _) | (_, ScanTrigger::Manual) => ScanTrigger::Manual,
                (_, next) => next,
            });
            return;
        }
        self.begin_scan(trigger);
    }

    fn begin_scan(&mut self, trigger: ScanTrigger) {
        if self.state.library_roots.is_empty() {
            library::ensure_starter_library(&mut self.state);
        }
        let roots: Vec<PathBuf> = self
            .state
            .library_roots
            .iter()
            .map(|r| canonical_clean(&PathBuf::from(r)))
            .collect();
        let excluded: Vec<PathBuf> = self.state.excluded.iter().map(PathBuf::from).collect();
        let included: Vec<PathBuf> = self.state.included.iter().map(PathBuf::from).collect();
        let only_included = self.state.settings.only_included;
        let settings = self.state.settings.clone();
        let extras = self.state.songs.clone();
        crate::console::log(format!("Scanning {} root(s) ({trigger:?})", roots.len()));
        let (tx, rx) = channel();
        self.scan_rx = Some(rx);
        self.scanning = true;
        self.scan_trigger = Some(trigger);
        self.scan_silent = trigger.is_silent();
        self.scan_seen = 0;
        self.scan_path.clear();
        self.scan_error = None;
        self.scan_feedback_dismissed = false;
        std::thread::spawn(move || {
            let result = library::scan_library(
                &roots,
                &excluded,
                &included,
                only_included,
                &settings,
                &extras,
                |seen, path| {
                    let _ = tx.send(ScanEvent::Progress(
                        seen,
                        path.file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default(),
                    ));
                },
            );
            let event = match result {
                Ok((songs, stats)) => ScanEvent::Done(songs, stats),
                Err(error) => ScanEvent::Failed(error.to_string()),
            };
            let _ = tx.send(event);
        });
    }

    /// Keep one recursive watcher per active library root. The watcher only
    /// signals changes; the existing scan worker still applies the filters,
    /// tag reads and duplicate rules.
    fn sync_library_watcher(&mut self, ctx: &egui::Context) {
        if !self.watchers_dirty {
            return;
        }
        self.watchers_dirty = false;
        let roots: Vec<PathBuf> = self
            .state
            .library_roots
            .iter()
            .map(|root| canonical_clean(&PathBuf::from(root)))
            .filter(|root| root.is_dir())
            .collect();
        if roots.is_empty() {
            self.library_watcher = None;
            self.watch_refresh_at = None;
            return;
        }
        if self
            .library_watcher
            .as_ref()
            .is_some_and(|watcher| watcher.watches(&roots))
        {
            return;
        }
        self.library_watcher = match crate::library_watch::LibraryWatcher::start(&roots, ctx) {
            Ok(watcher) => Some(watcher),
            Err(error) => {
                crate::console::log(format!("Library watch unavailable: {error}"));
                None
            }
        };
        self.watch_refresh_at = None;
    }

    fn poll_library_watcher(&mut self, ctx: &egui::Context) {
        let notices = self
            .library_watcher
            .as_ref()
            .map(|watcher| watcher.drain())
            .unwrap_or_default();
        if !notices.is_empty() {
            let song_paths: Vec<PathBuf> =
                self.songs.iter().map(|song| song.path.clone()).collect();
            let relevant = notices.iter().any(|notice| match notice {
                crate::library_watch::WatchNotice::Rescan => true,
                crate::library_watch::WatchNotice::Paths(paths) => {
                    crate::library_watch::paths_affect_library(paths, &song_paths)
                }
            });
            if relevant {
                self.watch_refresh_at = Some(Instant::now() + WATCH_DEBOUNCE);
            }
        }
        let Some(due) = self.watch_refresh_at else {
            return;
        };
        let now = Instant::now();
        if now >= due {
            self.watch_refresh_at = None;
            self.start_scan_with(ScanTrigger::LibraryChanged);
        } else {
            ctx.request_repaint_after(due - now);
        }
    }

    fn poll_scan(&mut self) {
        if self.scan_rx.is_none() {
            return;
        }
        let mut events = Vec::new();
        if let Some(rx) = &self.scan_rx {
            loop {
                match rx.try_recv() {
                    Ok(event) => events.push(event),
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        if !events.iter().any(|event| {
                            matches!(event, ScanEvent::Done(..) | ScanEvent::Failed(..))
                        }) {
                            events.push(ScanEvent::Failed(
                                "The scan worker stopped unexpectedly.".to_owned(),
                            ));
                        }
                        break;
                    }
                }
            }
        }
        let mut done = false;
        let mut restarted = false;
        for event in events {
            match event {
                ScanEvent::Progress(seen, name) => {
                    self.scan_seen = seen;
                    self.scan_path = name;
                }
                ScanEvent::Done(songs, stats) => {
                    done = true;
                    restarted = self.apply_scan(songs, stats);
                }
                ScanEvent::Failed(error) => {
                    done = true;
                    self.scanning = false;
                    self.scan_feedback_dismissed = false;
                    crate::console::log(format!("Scan failed: {error}"));
                    self.scan_error = Some(error);
                }
            }
        }
        if done && !restarted {
            self.scan_rx = None;
            self.scan_trigger = None;
            self.scan_silent = false;
            if let Some(trigger) = self.pending_scan.take() {
                self.begin_scan(trigger);
            }
        }
    }

    fn apply_scan(&mut self, mut songs: Vec<Song>, stats: library::ScanStats) -> bool {
        retain_visible_songs(&mut songs, &self.state.removed_songs);
        if songs.is_empty()
            && self.state.starter_library
            && !self.fallback_attempted
            && self.state.removed_songs.is_empty()
        {
            if let Some(demo) = library::bundled_demo_dir() {
                self.fallback_attempted = true;
                self.state.library_roots = vec![demo.to_string_lossy().to_string()];
                let trigger = self.scan_trigger.unwrap_or(ScanTrigger::Manual);
                self.scanning = false;
                self.scan_rx = None;
                self.begin_scan(trigger);
                return true;
            }
        }
        self.songs = songs;
        self.scanning = false;
        self.watchers_dirty = true;
        self.last_scan = Some(now_secs());
        library::save_library_cache(&self.state.library_roots, &self.songs);
        crate::console::log(format!(
            "Scan finished: {} songs, {} files seen, {} skipped",
            self.songs.len(),
            stats.files_seen,
            stats.skipped
        ));
        self.rebuild_groups();
        let roots: Vec<PathBuf> = self
            .state
            .library_roots
            .iter()
            .map(|r| canonical_clean(&PathBuf::from(r)))
            .collect();
        self.folders = FolderIndex::build(&self.songs, &roots);
        if self.folder_path.is_none() && roots.len() == 1 {
            self.folder_path = Some(roots[0].clone());
        }
        if self.state.queues.is_empty() && self.state.starter_library && !self.songs.is_empty() {
            let id = self.state.alloc_id();
            self.state.queues.push(Queue {
                id,
                name: self.t("All songs", "所有歌曲").to_owned(),
                songs: self.songs.iter().map(|s| s.key.clone()).collect(),
                index: 0,
                position: 0.0,
                updated: now_secs(),
            });
            self.state.active_queue = id;
        }
        for queue in &mut self.state.queues {
            queue
                .songs
                .retain(|key| self.songs.iter().any(|s| &s.key == key));
            if queue.songs.is_empty() {
                queue.index = 0;
                queue.position = 0.0;
            } else if queue.index >= queue.songs.len() {
                queue.index = queue.songs.len() - 1;
            }
        }
        let active_key = self
            .active_queue()
            .and_then(|q| q.songs.get(q.index))
            .cloned();
        if self
            .current_key
            .as_ref()
            .is_none_or(|key| !self.songs.iter().any(|s| &s.key == key))
        {
            self.current_key = active_key.or_else(|| self.songs.first().map(|s| s.key.clone()));
        }
        self.dirty = true;
        self.save_now();
        if std::env::var_os("LILT_AUTOPLAY").is_some() && !self.playing && !self.songs.is_empty() {
            self.toggle_play();
            if let Ok(seek) = std::env::var("LILT_SEEK") {
                if let Ok(seconds) = seek.parse::<f64>() {
                    self.seek_to(seconds);
                }
            }
            if std::env::var_os("LILT_PAUSE_AFTER_SEEK").is_some() {
                self.toggle_play();
            }
        }
        if let (Ok(start), Ok(end)) = (std::env::var("LILT_AB_A"), std::env::var("LILT_AB_B")) {
            if let (Ok(start), Ok(end)) = (start.parse::<f64>(), end.parse::<f64>()) {
                if end > start + 0.25 {
                    self.ab_loop = Some(AbLoop {
                        a: start,
                        b: Some(end),
                    });
                }
            }
        }
        if std::env::var_os("LILT_STOP_AFTER").is_some() {
            self.stop_after_current = true;
            self.drop_queued_next();
        }
        if let Ok(offset) = std::env::var("LILT_LYRICS_OFFSET") {
            if let (Ok(value), Some(key)) = (offset.parse::<i64>(), self.current_key.clone()) {
                self.set_lyrics_offset(&key, value);
                self.save_now();
            }
        }
        if std::env::var_os("LILT_LYRICS").is_some() {
            self.lyrics_open = true;
        }
        if std::env::var_os("LILT_DESKTOP_LYRICS").is_some() {
            self.state.settings.desktop_lyrics = true;
        }
        if std::env::var_os("LILT_DESKTOP_LYRICS_LOCKED").is_some() {
            self.state.settings.desktop_lyrics = true;
            self.state.settings.desktop_lyrics_locked = true;
        }
        if std::env::var_os("LILT_MINI_PLAYER").is_some() {
            self.state.settings.mini_player = true;
        }
        if let Ok(query) = std::env::var("LILT_SEARCH") {
            self.search = query;
        }
        if let Ok(sort) = std::env::var("LILT_SORT") {
            // Screenshot automation: exercise the sort-dependent A-Z rail.
            self.sort = match sort.as_str() {
                "artist" => SortMode::Artist,
                "album" => SortMode::Album,
                "duration" => SortMode::Duration,
                "date_added" => SortMode::DateAdded,
                "last_played" => SortMode::LastPlayed,
                "plays" => SortMode::Plays,
                "track" => SortMode::Track,
                "filename" => SortMode::Filename,
                _ => SortMode::Title,
            };
        }
        if let Ok(secs) = std::env::var("LILT_SLEEP_SECS") {
            if let Ok(seconds) = secs.parse::<u64>() {
                self.sleep_deadline = Some(Instant::now() + Duration::from_secs(seconds));
                self.sleep_total = seconds;
                self.sleep_wait_till_end = self.state.settings.sleep_wait_till_end;
                self.sleep_fade = self.state.settings.sleep_fade;
            }
        }
        if let Ok(detail) = std::env::var("LILT_DETAIL") {
            if let Some((kind, name)) = detail.split_once(':') {
                match kind {
                    "album" => {
                        self.page = Page::Albums;
                        self.open_album(name.to_owned());
                    }
                    "artist" => {
                        self.page = Page::Artists;
                        self.open_artist(name.to_owned());
                    }
                    "playlist" => {
                        if let Some(id) = self
                            .state
                            .playlists
                            .iter()
                            .find(|p| p.name.eq_ignore_ascii_case(name))
                            .map(|p| p.id)
                        {
                            self.page = Page::Playlists;
                            self.open_playlist(id);
                        }
                    }
                    "queue" => {
                        if let Some(id) = self.state.queues.first().map(|q| q.id) {
                            self.page = Page::Queues;
                            self.open_queue(id);
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Ok(modal) = std::env::var("LILT_MODAL") {
            self.selected.clear();
            if let Some(key) = self.current_key.clone() {
                self.selected.insert(key);
            }
            match modal.as_str() {
                "tag" => self.open_tag_editor(),
                "lyrics" => self.open_lyrics_editor(),
                "sleep" => self.open_sleep_timer(),
                "queue" => {
                    let keys = self.selected_or_current_keys();
                    self.add_to_active_queue(keys);
                }
                "load_queue" => {
                    if let Some(id) = self.active_queue().map(|q| q.id) {
                        self.modal = Some(Modal::LoadQueueFromPlaylist { queue_id: id });
                    }
                }
                "playlist" => {
                    self.modal = Some(Modal::NewPlaylist {
                        name: String::new(),
                        songs: self.selected_or_current_keys(),
                    });
                }
                "speed" => {
                    self.modal = Some(Modal::Speed {
                        value: self.state.settings.playback_speed,
                    });
                }
                "quark" => {
                    let preset = std::env::var("LILT_QUARK_PASTE").unwrap_or_default();
                    self.open_quark_link_modal(&preset);
                }
                "about" => self.modal = Some(Modal::About),
                "shortcuts" => self.modal = Some(Modal::Shortcuts),
                "missing" => self.open_missing_files(),
                "duplicates" => self.open_duplicates(),
                _ => {}
            }
        }
        false
    }

    pub fn touch_song_display_rev(&mut self) {
        self.song_display_rev = self.song_display_rev.wrapping_add(1);
    }

    pub fn rebuild_groups(&mut self) {
        self.search_cache = None;
        self.song_display_rev = self.song_display_rev.wrapping_add(1);
        self.song_index.clear();
        self.song_index.reserve(self.songs.len());
        for (index, song) in self.songs.iter().enumerate() {
            self.song_index.insert(song.key.clone(), index);
        }
        let mut album_map: HashMap<String, AlbumEntry> = HashMap::new();
        let mut artist_map: HashMap<String, ArtistEntry> = HashMap::new();
        for (index, song) in self.songs.iter().enumerate() {
            let album_key = format!(
                "{}\u{1f}{}",
                song.album.to_lowercase(),
                song.album_artist.to_lowercase()
            );
            let entry = album_map.entry(album_key).or_insert_with(|| AlbumEntry {
                name: song.display_album().to_owned(),
                artist: if song.album_artist.trim().is_empty() {
                    song.display_artist().to_owned()
                } else {
                    song.album_artist.clone()
                },
                songs: Vec::new(),
                duration: 0.0,
            });
            entry.songs.push(index);
            entry.duration += song.duration;
            let artist_entry = artist_map
                .entry(song.display_artist().to_lowercase())
                .or_insert_with(|| ArtistEntry {
                    name: song.display_artist().to_owned(),
                    songs: Vec::new(),
                    album_count: 0,
                });
            artist_entry.songs.push(index);
        }
        for artist in artist_map.values_mut() {
            let mut albums: HashSet<String> = HashSet::new();
            for index in &artist.songs {
                albums.insert(self.songs[*index].album.to_lowercase());
            }
            artist.album_count = albums.len();
        }
        let mut albums: Vec<AlbumEntry> = album_map.into_values().collect();
        albums.sort_by(|a, b| pinyin_sort_key(&a.name).cmp(&pinyin_sort_key(&b.name)));
        let mut artists: Vec<ArtistEntry> = artist_map.into_values().collect();
        artists.sort_by(|a, b| pinyin_sort_key(&a.name).cmp(&pinyin_sort_key(&b.name)));
        self.albums = albums;
        self.artists = artists;
    }

    pub fn ensure_song_list(&mut self, kind: SongListKind, sort: SortMode, desc: bool) {
        if let Some(cache) = &self.song_list_cache {
            if cache.revision == self.song_display_rev
                && cache.kind == kind
                && cache.sort == sort
                && cache.desc == desc
            {
                return;
            }
        }
        let indices = match kind {
            SongListKind::Songs => filter_and_sort(&self.songs, "", sort, desc, None, None),
            SongListKind::Favorites => {
                let rows: Vec<usize> = self
                    .songs
                    .iter()
                    .enumerate()
                    .filter(|(_, song)| song.favorite)
                    .map(|(index, _)| index)
                    .collect();
                sort_favorite_indices(&self.songs, rows, sort, desc)
            }
            SongListKind::Most => {
                let mut rows = filter_and_sort(&self.songs, "", SortMode::Plays, true, None, None);
                rows.retain(|index| self.songs[*index].play_count > 0);
                rows
            }
            SongListKind::Recent => {
                filter_and_sort(&self.songs, "", SortMode::DateAdded, true, None, None)
            }
            SongListKind::History => {
                let mut rows =
                    filter_and_sort(&self.songs, "", SortMode::LastPlayed, true, None, None);
                rows.retain(|index| self.songs[*index].last_played.is_some());
                rows
            }
        };
        let keys: Vec<String> = indices
            .iter()
            .map(|index| self.songs[*index].key.clone())
            .collect();
        let total_duration: f64 = indices
            .iter()
            .map(|index| self.songs[*index].duration)
            .sum();
        let mut letters: Vec<(char, usize)> = Vec::new();
        if crate::ui::common::sort_has_index(sort) {
            for (position, index) in indices.iter().enumerate() {
                if let Some(letter) = crate::ui::common::index_char_for(&self.songs[*index], sort) {
                    if !letters.iter().any(|(existing, _)| *existing == letter) {
                        letters.push((letter, position));
                    }
                }
            }
            letters.sort_by_key(|(letter, _)| *letter);
        }
        self.song_list_cache = Some(SongListCache {
            revision: self.song_display_rev,
            kind,
            sort,
            desc,
            indices: indices.into(),
            keys: keys.into(),
            letters: letters.into(),
            total_duration,
        });
    }

    pub fn song_list_snapshot(
        &mut self,
        kind: SongListKind,
        sort: SortMode,
        desc: bool,
    ) -> (Arc<[usize]>, Arc<[String]>, Arc<[(char, usize)]>, f64) {
        self.ensure_song_list(kind, sort, desc);
        let cache = self.song_list_cache.as_ref().expect("song list cache");
        (
            cache.indices.clone(),
            cache.keys.clone(),
            cache.letters.clone(),
            cache.total_duration,
        )
    }

    pub fn save_now(&mut self) {
        let _ = library::save_state(&self.state);
        self.dirty = false;
        self.last_save = Instant::now();
    }

    fn maybe_save(&mut self) {
        if self.dirty && self.last_save.elapsed() > Duration::from_millis(900) {
            self.save_now();
        }
    }

    /// Applies the saved main-window geometry once, after the first frame has
    /// created the native window. Screenshot runs keep their requested size.
    fn apply_window_geometry(&mut self, ctx: &egui::Context) {
        if self.window_geometry_applied || self.screenshot.is_some() {
            return;
        }
        self.window_geometry_applied = true;
        // Do not read the viewport back until the queued geometry commands
        // have reached the native window, or the default size would overwrite
        // the settings we are trying to restore.
        self.window_geometry_guard_until = Instant::now() + Duration::from_millis(800);
        let settings = &self.state.settings;
        if let Some(size) = settings.main_window_size {
            if size[0].is_finite() && size[1].is_finite() {
                // `main_window_size` stores the content area. The custom
                // caption bar lives inside the borderless window, so add its
                // height when translating back to a winit inner size.
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                    size[0].max(720.0),
                    size[1].max(540.0) + crate::ui::title_bar::HEIGHT,
                )));
            }
        }
        if let Some(position) = settings.main_window_position {
            if position[0].is_finite() && position[1].is_finite() {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                    position[0],
                    position[1],
                )));
            }
        }
        if settings.main_window_maximized {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }
    }

    fn remember_window_geometry(&mut self, ctx: &egui::Context) {
        if self.screenshot.is_some()
            || self.hidden_to_tray
            || Instant::now() < self.window_geometry_guard_until
        {
            return;
        }
        let (maximized, outer, inner) = ctx.input(|input| {
            let viewport = input.viewport();
            (viewport.maximized, viewport.outer_rect, viewport.inner_rect)
        });
        let Some(maximized) = maximized else {
            return;
        };
        let mut changed = false;
        if maximized {
            // Keep the previous normal geometry so unmaximizing on the next
            // launch still returns to a useful size.
            if !self.state.settings.main_window_maximized {
                self.state.settings.main_window_maximized = true;
                changed = true;
            }
        } else if let (Some(outer), Some(inner)) = (outer, inner) {
            if self.state.settings.main_window_maximized {
                self.state.settings.main_window_maximized = false;
                changed = true;
            }
            let position = [outer.min.x, outer.min.y];
            if position_changed(self.state.settings.main_window_position, position) {
                self.state.settings.main_window_position = Some(position);
                changed = true;
            }
            // Persist the content area rather than the outer borderless
            // window size, so applying it next launch adds the caption bar
            // exactly once.
            let size = [
                inner.width(),
                (inner.height() - crate::ui::title_bar::HEIGHT).max(1.0),
            ];
            if size[0] > 1.0
                && size[1] > 1.0
                && size_changed(self.state.settings.main_window_size, size)
            {
                self.state.settings.main_window_size = Some(size);
                changed = true;
            }
        }
        if changed {
            self.dirty = true;
        }
    }

    fn remember_companion_geometry(&mut self) {
        let geometry = self.companions.geometry();
        let mut changed = false;
        if let Some(position) = geometry.lyrics_position {
            let value = [position.x, position.y];
            if position_changed(self.state.settings.desktop_lyrics_position, value) {
                self.state.settings.desktop_lyrics_position = Some(value);
                changed = true;
            }
        }
        if let Some(size) = geometry.lyrics_size {
            let value = [size.x, size.y];
            if size.x > 1.0
                && size.y > 1.0
                && size_changed(self.state.settings.desktop_lyrics_size, value)
            {
                self.state.settings.desktop_lyrics_size = Some(value);
                changed = true;
            }
        }
        if let Some(position) = geometry.mini_position {
            let value = [position.x, position.y];
            if position_changed(self.state.settings.mini_player_position, value) {
                self.state.settings.mini_player_position = Some(value);
                changed = true;
            }
        }
        if let Some(size) = geometry.mini_size {
            let value = [size.x, size.y];
            if size.x > 1.0
                && size.y > 1.0
                && size_changed(self.state.settings.mini_player_size, value)
            {
                self.state.settings.mini_player_size = Some(value);
                changed = true;
            }
        }
        if changed {
            self.dirty = true;
        }
    }

    /// Detect location and overlay changes once per frame. The page fade uses
    /// a hash so every entry point (`navigate`, detail links, folder opens,
    /// back) triggers the same transition without touching each call site.
    fn track_transition_state(&mut self) {
        let marker = self.page_marker_hash();
        match self.page_marker {
            None => self.page_marker = Some(marker),
            Some(previous) if previous != marker => {
                self.page_marker = Some(marker);
                self.page_transition_at = Some(Instant::now());
            }
            _ => {}
        }
        if self.now_playing && !self.was_now_playing {
            self.now_playing_since = Some(Instant::now());
        } else if !self.now_playing && self.was_now_playing {
            self.now_playing_since = None;
        }
        self.was_now_playing = self.now_playing;
    }

    fn page_marker_hash(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (self.page as u8).hash(&mut hasher);
        if self.page == Page::Settings {
            (self.settings_tab as u8).hash(&mut hasher);
        }
        match &self.detail {
            None => 0u8.hash(&mut hasher),
            Some(DetailPage::Album(name)) => {
                1u8.hash(&mut hasher);
                name.hash(&mut hasher);
            }
            Some(DetailPage::Artist(name)) => {
                2u8.hash(&mut hasher);
                name.hash(&mut hasher);
            }
            Some(DetailPage::Playlist(id)) => {
                3u8.hash(&mut hasher);
                id.hash(&mut hasher);
            }
            Some(DetailPage::Queue(id)) => {
                4u8.hash(&mut hasher);
                id.hash(&mut hasher);
            }
        }
        self.folder_path.hash(&mut hasher);
        hasher.finish()
    }

    pub fn song_by_key(&self, key: &str) -> Option<&Song> {
        if let Some(song) = self.lan_songs.get(key) {
            return Some(song);
        }
        self.song_index
            .get(key)
            .and_then(|index| self.songs.get(*index))
            .filter(|song| song.key == key)
    }

    pub fn is_remote_key(&self, key: &str) -> bool {
        key.starts_with(crate::lan::LAN_KEY_PREFIX)
    }

    pub fn key_media_id(key: &str) -> Option<u64> {
        key.strip_prefix(crate::lan::LAN_KEY_PREFIX)?
            .rsplit_once(':')?
            .1
            .parse()
            .ok()
    }

    pub fn remote_media_id(&self, key: &str) -> Option<u64> {
        Self::key_media_id(key)
    }

    pub fn remote_phone_id<'a>(&self, key: &'a str) -> Option<&'a str> {
        let rest = key.strip_prefix(crate::lan::LAN_KEY_PREFIX)?;
        rest.rsplit_once(':').map(|(phone, _)| phone)
    }

    fn lan_key(phone_id: &str, media_id: u64) -> String {
        format!("{}{phone_id}:{media_id}", crate::lan::LAN_KEY_PREFIX)
    }

    fn remote_to_song(key: &str, remote: &RemoteSong, path: Option<PathBuf>) -> Song {
        let extension = Path::new(&remote.display_name)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("audio")
            .to_ascii_lowercase();
        Song {
            key: key.to_owned(),
            path: path.unwrap_or_default(),
            title: remote.title.clone(),
            artist: remote.artist.clone(),
            album: remote.album.clone(),
            album_artist: remote.artist.clone(),
            genre: String::new(),
            year: if remote.year > 0 {
                remote.year.to_string()
            } else {
                String::new()
            },
            track: remote.track,
            disc: 0,
            duration: remote.duration_secs(),
            sample_rate: 0,
            channels: 0,
            bitrate: 0,
            format: extension,
            size: remote.size,
            modified: remote.date_added / 1000,
            added: remote.date_added / 1000,
            favorite: remote.favorite,
            favorite_at: remote.favorite_at / 1000,
            play_count: remote.play_count,
            last_played: (remote.last_played_at > 0).then_some(remote.last_played_at / 1000),
            last_position: 0.0,
            lyrics_override: None,
            lyrics_source: LyricsSource::Local,
            lyrics_provider: String::new(),
            lyrics_autofetch: false,
            cover_path: None,
            replay_gain: None,
            bookmarks: Vec::new(),
        }
    }

    fn lan_apply_library(&mut self, snapshot: LibrarySnapshot) {
        let Some(phone_id) = self
            .lan
            .ui
            .paired
            .as_ref()
            .map(|phone| phone.phone_id.clone())
            .or_else(|| (!snapshot.phone_id.is_empty()).then(|| snapshot.phone_id.clone()))
        else {
            return;
        };
        let old_current = self.current_key.clone();
        let mut new_songs = HashMap::new();
        let mut new_meta = HashMap::new();
        for remote in &snapshot.songs {
            let key = Self::lan_key(&phone_id, remote.id);
            let cached = self.lan.cached_file_now(&phone_id, remote);
            new_songs.insert(key.clone(), Self::remote_to_song(&key, remote, cached));
            new_meta.insert(remote.id, remote.clone());
        }
        // Keep the currently playing remote track alive even if it was just
        // removed from the phone library; the cached file can finish.
        if let Some(current) = old_current.as_ref().filter(|key| self.is_remote_key(key)) {
            if !new_songs.contains_key(current) {
                if let Some(old) = self.lan_songs.get(current).cloned() {
                    new_songs.insert(current.clone(), old);
                }
            }
        }
        self.lan_songs = new_songs;
        self.lan_remote_meta = new_meta;
        // Apply current phone statistics to runtime songs.
        if let Some(stats) = self.lan.ui.stats.clone() {
            self.lan_apply_stats(&stats);
        }
        // Prune the runtime-only LAN queue of songs that vanished from the
        // phone, preserving the current track if it is still cached.
        let current = self.current_key.clone();
        if let Some(queue) = self
            .state
            .queues
            .iter_mut()
            .find(|queue| queue.id == crate::lan::LAN_QUEUE_ID)
        {
            let before = queue.index;
            let mut index = 0usize;
            let mut songs = Vec::with_capacity(queue.songs.len());
            for (position, key) in queue.songs.iter().enumerate() {
                if self.lan_songs.contains_key(key) || Some(key) == current.as_ref() {
                    if position < before {
                        index += 1;
                    }
                    songs.push(key.clone());
                }
            }
            queue.songs = songs;
            queue.index = index.min(queue.songs.len().saturating_sub(1));
            queue.updated = now_secs();
        }
        self.song_display_rev = self.song_display_rev.wrapping_add(1);
        self.now_playing_media_key = None;
        self.queue_scroll_to_current = true;
    }

    fn lan_apply_stats(&mut self, stats: &StatsSnapshot) {
        if self.lan_songs.is_empty() {
            return;
        }
        for state in &stats.states {
            for song in self.lan_songs.values_mut() {
                if Self::key_media_id(&song.key) == Some(state.id) {
                    song.play_count = state.play_count;
                    song.favorite = state.favorite;
                    song.favorite_at = state.favorite_at / 1000;
                    if state.last_played_at > 0 {
                        song.last_played = Some(state.last_played_at / 1000);
                    }
                }
            }
            if let Some(meta) = self.lan_remote_meta.get_mut(&state.id) {
                meta.play_count = state.play_count;
                meta.favorite = state.favorite;
                meta.favorite_at = state.favorite_at;
                meta.last_played_at = state.last_played_at;
            }
        }
    }

    /// Starts a queue made of songs from the currently connected phone. The
    /// queue is runtime-only (hidden from queue lists and stripped on save).
    pub fn play_remote_songs(&mut self, songs: Vec<RemoteSong>, index: usize, name: &str) {
        let Some(phone_id) = self
            .lan
            .ui
            .paired
            .as_ref()
            .map(|phone| phone.phone_id.clone())
        else {
            self.notify(self.t("Connect a phone first", "请先连接手机").to_owned());
            return;
        };
        let mut keys = Vec::new();
        for remote in songs {
            let key = Self::lan_key(&phone_id, remote.id);
            if !self.lan_songs.contains_key(&key) {
                let cached = self.lan.cached_file_now(&phone_id, &remote);
                self.lan_songs
                    .insert(key.clone(), Self::remote_to_song(&key, &remote, cached));
                self.lan_remote_meta.insert(remote.id, remote);
            }
            keys.push(key);
        }
        if keys.is_empty() {
            return;
        }
        let start = index.min(keys.len().saturating_sub(1));
        self.clear_stop_after_current();
        self.forced_next_remaining = 0;
        if !self.search.trim().is_empty() {
            let searched = self.search.trim().to_owned();
            self.record_search(&searched);
        }
        let queue_name = name.trim();
        let queue_name = if queue_name.is_empty() {
            self.t("Phone library", "手机曲库").to_owned()
        } else {
            queue_name.to_owned()
        };
        if let Some(queue) = self
            .state
            .queues
            .iter_mut()
            .find(|queue| queue.id == crate::lan::LAN_QUEUE_ID)
        {
            queue.name = queue_name;
            queue.songs = keys;
            queue.index = start;
            queue.position = 0.0;
            queue.updated = now_secs();
        } else {
            self.state.queues.push(Queue {
                id: crate::lan::LAN_QUEUE_ID,
                name: queue_name,
                songs: keys,
                index: start,
                position: 0.0,
                updated: now_secs(),
            });
        }
        self.state.active_queue = crate::lan::LAN_QUEUE_ID;
        self.start_index(start, 0.0);
    }

    pub fn remote_play_next(&mut self, remote: &RemoteSong) -> bool {
        let Some(phone_id) = self
            .lan
            .ui
            .paired
            .as_ref()
            .map(|phone| phone.phone_id.clone())
        else {
            return false;
        };
        let key = Self::lan_key(&phone_id, remote.id);
        if !self.lan_songs.contains_key(&key) {
            let cached = self.lan.cached_file_now(&phone_id, remote);
            self.lan_songs
                .insert(key.clone(), Self::remote_to_song(&key, remote, cached));
            self.lan_remote_meta.insert(remote.id, remote.clone());
        }
        if self.state.active_queue != crate::lan::LAN_QUEUE_ID {
            self.notify(
                self.t(
                    "Start playing from the phone library first",
                    "请先从手机曲库开始播放",
                )
                .to_owned(),
            );
            return false;
        }
        self.play_next(&key)
    }

    // ---- phone library playback/statistics helpers -------------------------

    fn lan_finish_play_instance(&mut self) {
        self.lan_flush_listen_checkpoint();
        self.lan_play_id = None;
        self.lan_play_media = None;
        self.lan_play_listened_ms = 0.0;
    }

    fn lan_flush_listen_checkpoint(&mut self) {
        let (Some(play_id), Some(media_id)) = (self.lan_play_id.clone(), self.lan_play_media)
        else {
            self.lan_last_checkpoint = Instant::now();
            return;
        };
        let total_ms = self.lan_play_listened_ms.max(0.0).floor() as u64;
        if total_ms > 0 {
            self.lan.queue_event(OutboxEvent::listen(
                crate::lan::new_event_id("chk"),
                play_id,
                media_id,
                total_ms,
                crate::lan::now_millis(),
            ));
        }
        self.lan_last_checkpoint = Instant::now();
    }

    fn lan_on_remote_play_started(&mut self, key: &str) {
        let Some(media_id) = self.remote_media_id(key) else {
            return;
        };
        if self.lan_play_id.is_some() {
            self.lan_finish_play_instance();
        }
        self.lan_play_id = Some(crate::lan::new_event_id("play"));
        self.lan_play_media = Some(media_id);
        self.lan_play_listened_ms = 0.0;
        self.lan_last_checkpoint = Instant::now();
        self.lan.queue_event(OutboxEvent::play_started(
            crate::lan::new_event_id("evt"),
            media_id,
            crate::lan::now_millis(),
        ));
        self.lan_prefetch_next();
    }

    fn lan_mark_counted(&mut self, key: &str) {
        let Some(media_id) = self.remote_media_id(key) else {
            return;
        };
        self.lan.queue_event(OutboxEvent::play_counted(
            crate::lan::new_event_id("evt"),
            media_id,
            crate::lan::now_millis(),
        ));
    }

    fn lan_prefetch_next(&mut self) {
        let Some((len, current)) = self.active_queue().map(|q| (q.songs.len(), q.index)) else {
            return;
        };
        if self.state.active_queue != crate::lan::LAN_QUEUE_ID || len == 0 {
            return;
        }
        let Some(phone_id) = self.lan.active_phone_id().map(str::to_owned) else {
            return;
        };
        let Some(next_index) = self.upcoming_index(current, len, true) else {
            return;
        };
        if next_index == current {
            return;
        }
        let Some(next_key) = self
            .active_queue()
            .and_then(|queue| queue.songs.get(next_index))
            .cloned()
        else {
            return;
        };
        if !self.is_remote_key(&next_key) {
            return;
        }
        let Some(media_id) = self.remote_media_id(&next_key) else {
            return;
        };
        let Some(remote) = self.lan_remote_meta.get(&media_id).cloned() else {
            return;
        };
        if let Some(path) = self.lan.cached_file_now(&phone_id, &remote) {
            if let Some(song) = self.lan_songs.get_mut(&next_key) {
                song.path = path;
            }
            if self.playing && self.state.settings.gapless && self.pending_next.is_none() {
                self.queue_next();
            }
        } else {
            self.lan.request_download(&remote, true);
        }
    }

    fn lan_begin_remote_load(&mut self, index: usize, key: String, media_id: u64) {
        if let Some(old) = self.lan_pending_media.take() {
            if old != media_id {
                self.lan.cancel_download(old);
            }
        }
        if let Some(audio) = &mut self.audio {
            audio.stop();
        }
        self.pending_next = None;
        self.fade = None;
        self.ab_loop = None;
        self.counted_current = false;
        self.lyrics = None;
        self.lyrics_for = None;
        self.last_play_pos = 0.0;
        self.last_pos_save = Instant::now();
        self.playing = false;
        self.current_key = Some(key);
        if let Some(queue) = self.state.active_queue_mut() {
            queue.index = index;
            queue.position = 0.0;
            queue.updated = now_secs();
        }
        self.lan_pending_media = Some(media_id);
        if let Some(remote) = self.lan_remote_meta.get(&media_id).cloned() {
            self.lan.request_download(&remote, false);
        } else {
            self.lan_pending_media = None;
            self.notify(
                self.t(
                    "This song is no longer on the phone",
                    "手机曲库中已没有这首歌",
                )
                .to_owned(),
            );
        }
        self.song_display_rev = self.song_display_rev.wrapping_add(1);
    }

    fn lan_handle_download_ready(&mut self, media_id: u64, path: PathBuf) {
        for song in self.lan_songs.values_mut() {
            if Self::key_media_id(&song.key) == Some(media_id) {
                song.path = path.clone();
            }
        }
        if self.lan_pending_media == Some(media_id) {
            self.lan_pending_media = None;
            let Some(index) = self.active_queue().map(|queue| queue.index) else {
                return;
            };
            let matches = self.state.active_queue == crate::lan::LAN_QUEUE_ID
                && self
                    .active_queue()
                    .and_then(|queue| queue.songs.get(index))
                    .and_then(|key| self.remote_media_id(key))
                    == Some(media_id);
            if matches {
                self.start_index(index, 0.0);
            }
        } else if self.playing
            && self.state.active_queue == crate::lan::LAN_QUEUE_ID
            && self.state.settings.gapless
            && self.pending_next.is_none()
        {
            self.queue_next();
        }
        self.song_display_rev = self.song_display_rev.wrapping_add(1);
    }

    fn lan_handle_download_failed(&mut self, media_id: u64, message: String) {
        if self.lan_pending_media == Some(media_id) {
            self.lan_pending_media = None;
            self.playing = false;
            self.notify(format!(
                "{}: {message}",
                self.t(
                    "Could not read the song from the phone",
                    "从手机读取歌曲失败"
                )
            ));
        }
    }

    fn lan_cover_bytes(&mut self, song: &Song) -> Option<Vec<u8>> {
        let media_id = self.remote_media_id(&song.key)?;
        let phone_id = self.remote_phone_id(&song.key)?.to_owned();
        let cache_path = crate::lan::cover_cache_path(&phone_id, media_id);
        if let Ok(bytes) = std::fs::read(&cache_path) {
            if !bytes.is_empty() {
                return Some(bytes);
            }
        }
        // The cached audio file may carry embedded art; show that immediately
        // while the phone's album cover arrives in the background.
        if song.path.is_file() {
            if let Some(bytes) = library::read_cover(&song.path) {
                return Some(bytes);
            }
        }
        if self.lan_cover_inflight.contains(&media_id) {
            return None;
        }
        let Some((base, token)) = self.lan.media_target() else {
            return None;
        };
        self.lan_cover_inflight.insert(media_id);
        let tx = self.lan_media_tx.clone();
        thread::spawn(move || {
            let result = crate::lan::fetch_cover_blocking(&base, &token, media_id);
            if let Ok(bytes) = &result {
                if let Some(parent) = cache_path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(&cache_path, bytes);
            }
            let _ = tx.send(LanMediaFetch::Cover { media_id, result });
        });
        None
    }

    fn request_lan_lyrics(&mut self, song: &Song) {
        let key = song.key.clone();
        if self.lan_lyrics_inflight.contains(&key) || self.lan_lyrics_cache.contains_key(&key) {
            return;
        }
        let Some(media_id) = self.remote_media_id(&key) else {
            return;
        };
        let Some((base, token)) = self.lan.media_target() else {
            return;
        };
        self.lan_lyrics_inflight.insert(key.clone());
        let tx = self.lan_media_tx.clone();
        thread::spawn(move || {
            let result = crate::lan::fetch_lyrics_blocking(&base, &token, media_id);
            let _ = tx.send(LanMediaFetch::Lyrics { key, result });
        });
    }

    fn lan_reset_for_phone(&mut self, phone_id: &str) {
        let belongs_to_phone = self
            .lan_songs
            .keys()
            .next()
            .and_then(|key| self.remote_phone_id(key))
            .is_some_and(|existing| existing == phone_id);
        if belongs_to_phone {
            return;
        }
        let current_remote = self
            .current_key
            .as_deref()
            .is_some_and(|key| self.is_remote_key(key));
        if current_remote {
            self.lan_finish_play_instance();
            if let Some(audio) = &mut self.audio {
                audio.stop();
            }
            self.playing = false;
            self.current_key = None;
        }
        self.lan_songs.clear();
        self.lan_remote_meta.clear();
        self.lan_lyrics_cache.clear();
        self.lan_lyrics_offset.clear();
        self.lan_pending_media = None;
        self.lan_play_id = None;
        self.lan_play_media = None;
        self.state
            .queues
            .retain(|queue| queue.id != crate::lan::LAN_QUEUE_ID);
        if self.state.active_queue == crate::lan::LAN_QUEUE_ID {
            self.state.active_queue = self.state.queues.first().map(|q| q.id).unwrap_or(0);
        }
        self.cover_cache.clear();
        self.cover_palette_cache.clear();
        self.song_display_rev = self.song_display_rev.wrapping_add(1);
    }

    fn lan_clear_runtime(&mut self) {
        self.lan_finish_play_instance();
        if self
            .current_key
            .as_deref()
            .is_some_and(|key| self.is_remote_key(key))
        {
            if let Some(audio) = &mut self.audio {
                audio.stop();
            }
            self.playing = false;
            self.current_key = None;
        }
        self.lan_songs.clear();
        self.lan_remote_meta.clear();
        self.lan_lyrics_cache.clear();
        self.lan_lyrics_offset.clear();
        self.lan_pending_media = None;
        self.state
            .queues
            .retain(|queue| queue.id != crate::lan::LAN_QUEUE_ID);
        if self.state.active_queue == crate::lan::LAN_QUEUE_ID {
            self.state.active_queue = self.state.queues.first().map(|q| q.id).unwrap_or(0);
        }
        self.cover_cache.clear();
        self.cover_palette_cache.clear();
        self.song_display_rev = self.song_display_rev.wrapping_add(1);
    }

    fn poll_lan(&mut self, ctx: &egui::Context) {
        self.lan.tick();
        while let Ok(fetch) = self.lan_media_rx.try_recv() {
            match fetch {
                LanMediaFetch::Cover { media_id, result } => {
                    self.lan_cover_inflight.remove(&media_id);
                    if result.is_ok() {
                        self.clear_cover_cache();
                    }
                    ctx.request_repaint();
                }
                LanMediaFetch::Lyrics { key, result } => {
                    self.lan_lyrics_inflight.remove(&key);
                    match result {
                        Ok(payload) => {
                            self.lan_lyrics_offset
                                .insert(key.clone(), payload.offset_ms);
                            let entry = if payload.text.trim().is_empty() {
                                None
                            } else {
                                Some((payload.text, payload.offset_ms))
                            };
                            self.lan_lyrics_cache.insert(key.clone(), entry);
                        }
                        Err(_) => {
                            self.lan_lyrics_cache.insert(key.clone(), None);
                        }
                    }
                    if self.current_key.as_deref() == Some(key.as_str()) {
                        self.lyrics_for = None;
                    }
                    ctx.request_repaint();
                }
            }
        }
        let events = self.lan.poll();
        for event in events {
            match event {
                LanEvent::Connected(session) => {
                    self.lan_reset_for_phone(&session.phone_id);
                    self.lan_pair_target = None;
                    self.lan_pair_code.clear();
                }
                LanEvent::Disconnected { message } => {
                    if let Some(message) = message {
                        self.notify(message);
                    }
                }
                LanEvent::Unpaired => {
                    self.lan_clear_runtime();
                }
                LanEvent::LibraryUpdated(snapshot) => {
                    self.lan_apply_library(snapshot);
                    ctx.request_repaint();
                }
                LanEvent::StatsUpdated(stats) => {
                    self.lan_apply_stats(&stats);
                    self.song_display_rev = self.song_display_rev.wrapping_add(1);
                    ctx.request_repaint();
                }
                LanEvent::DownloadProgress { .. } => {
                    ctx.request_repaint_after(Duration::from_millis(150));
                }
                LanEvent::DownloadReady { media_id, path } => {
                    self.lan_handle_download_ready(media_id, path);
                    ctx.request_repaint();
                }
                LanEvent::DownloadFailed { media_id, message } => {
                    self.lan_handle_download_failed(media_id, message);
                    ctx.request_repaint();
                }
            }
        }
        if std::env::var_os("LILT_LAN_AUTOPLAY").is_some()
            && self
                .current_key
                .as_deref()
                .is_none_or(|key| !self.is_remote_key(key))
        {
            if let Some(snapshot) = self.lan.ui.library.clone() {
                if !snapshot.songs.is_empty() {
                    let songs = snapshot.songs;
                    self.play_remote_songs(songs, 0, "Phone library");
                }
            }
        }
    }

    pub fn current_song(&self) -> Option<&Song> {
        self.current_key
            .as_deref()
            .and_then(|key| self.song_by_key(key))
    }

    pub fn active_queue(&self) -> Option<&Queue> {
        self.state.active_queue()
    }

    pub fn active_queue_songs(&self) -> Vec<&Song> {
        let Some(queue) = self.active_queue() else {
            return Vec::new();
        };
        queue
            .songs
            .iter()
            .filter_map(|key| self.song_by_key(key))
            .collect()
    }

    pub fn queue_songs_for(&self, id: u64) -> Vec<&Song> {
        self.state
            .queue_by_id(id)
            .map(|queue| {
                queue
                    .songs
                    .iter()
                    .filter_map(|key| self.song_by_key(key))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn position(&self) -> f64 {
        if let Some(audio) = &self.audio {
            if audio.loaded() {
                return audio.position();
            }
        }
        self.active_queue()
            .map(|q| q.position)
            .unwrap_or(self.last_play_pos)
    }

    pub fn duration(&self) -> f64 {
        self.current_song().map(|s| s.duration).unwrap_or(0.0)
    }

    pub fn sleep_remaining(&self) -> Option<u64> {
        self.sleep_deadline
            .map(|deadline| deadline.saturating_duration_since(Instant::now()).as_secs())
    }

    pub fn ensure_audio(&mut self) -> bool {
        if self.audio.is_some() {
            return true;
        }
        let wanted = self.state.settings.output_device.clone();
        match AudioEngine::new(self.eq_shared.clone(), &wanted) {
            Ok(engine) => {
                self.audio = Some(engine);
                true
            }
            Err(error) => {
                self.notify(error);
                false
            }
        }
    }

    pub fn refresh_output_devices(&mut self) {
        self.output_devices = AudioEngine::output_devices();
        let current = self.state.settings.output_device.clone();
        if !current.is_empty() && !self.output_devices.iter().any(|name| name == &current) {
            self.state.settings.output_device.clear();
            self.dirty = true;
        }
    }

    pub fn test_audio_output(&mut self) {
        if self.audio.is_none() && !self.ensure_audio() {
            return;
        }
        if let Some(audio) = &mut self.audio {
            if let Err(error) = audio.play_test_tone() {
                self.notify(error);
            } else {
                let label = audio.device_name().to_owned();
                self.notify(format!("Test tone on {label}"));
            }
        }
    }

    pub fn set_output_device(&mut self, name: String) {
        if self.state.settings.output_device == name {
            return;
        }
        let was_playing = self.playing;
        let position = self.position();
        let index = self.active_queue().map(|queue| queue.index).unwrap_or(0);
        self.state.settings.output_device = name;
        self.audio = None;
        self.fade = None;
        self.playing = false;
        self.dirty = true;
        self.save_now();
        if self.ensure_audio() {
            let label = self
                .audio
                .as_ref()
                .map(|audio| audio.device_name().to_owned())
                .unwrap_or_else(|| "system default".to_owned());
            self.notify(format!("Sound output: {label}"));
            if was_playing {
                self.start_index(index, position);
            } else if let Some(audio) = &mut self.audio {
                let _ = audio.play_test_tone();
            }
        }
    }

    fn is_daylight(&self) -> bool {
        let minute = theme::local_minute_of_day();
        minute >= self.state.settings.day_start_minutes
            && minute < self.state.settings.day_end_minutes
    }

    fn effective_volume(&self) -> f32 {
        let mut volume = self.state.settings.volume.clamp(0.0, 1.0);
        if self.state.settings.normalize {
            if let Some(gain) = self.current_song().and_then(|s| s.replay_gain) {
                volume *= 10f32.powf(gain / 20.0);
            }
        }
        volume.clamp(0.0, 1.0)
    }

    fn next_random(&mut self, max: usize) -> usize {
        next_random_value(&mut self.rng_state, max)
    }

    /// Builds the stable shuffle order once per queue and keeps it until the
    /// queue content changes. The current song is pinned first and the rest of
    /// the queue is shuffled once, exactly like Kugou's `shuffleBuffer_`.
    fn ensure_shuffle_order(&mut self, current: usize, queue_len: usize) {
        if queue_len == 0 {
            self.shuffle_order.clear();
            self.shuffle_pos = 0;
            self.shuffle_key = None;
            return;
        }
        let current = current.min(queue_len - 1);
        let key = self.active_queue().map(queue_shuffle_key);
        let valid = self.shuffle_key == key
            && self.shuffle_order.len() == queue_len
            && self.shuffle_order.iter().all(|&index| index < queue_len)
            && self.shuffle_order.contains(&current);
        if !valid {
            self.shuffle_order = build_shuffle_order(current, queue_len, &mut self.rng_state);
            self.shuffle_pos = 0;
            self.shuffle_key = key;
        }
    }

    /// Points the shuffle cursor at the song that just became current.
    fn sync_shuffle_position(&mut self, current: usize, queue_len: usize) {
        if !self.shuffle || queue_len == 0 {
            return;
        }
        self.ensure_shuffle_order(current, queue_len);
        if let Some(pos) = self
            .shuffle_order
            .iter()
            .position(|&index| index == current)
        {
            self.shuffle_pos = pos;
        }
    }

    /// Peek at the next song in the fixed shuffle order. The cursor is moved by
    /// `sync_shuffle_position` when the track actually starts, so gapless
    /// preloading never advances the order ahead of playback.
    fn shuffle_next_index(&mut self, current: usize, queue_len: usize) -> usize {
        if queue_len <= 1 {
            return 0;
        }
        self.ensure_shuffle_order(current, queue_len);
        if self.shuffle_pos + 1 < self.shuffle_order.len() {
            self.shuffle_order[self.shuffle_pos + 1]
        } else {
            self.shuffle_order[0]
        }
    }

    /// Walk backwards through the same fixed order used by next. This is what
    /// makes next-then-previous return to the song that was playing before.
    fn shuffle_prev_index(&mut self, current: usize, queue_len: usize) -> usize {
        if queue_len <= 1 {
            return 0;
        }
        self.ensure_shuffle_order(current, queue_len);
        if self.shuffle_pos > 0 {
            self.shuffle_order[self.shuffle_pos - 1]
        } else {
            self.shuffle_order[self.shuffle_order.len() - 1]
        }
    }

    fn reset_shuffle_cycle(&mut self) {
        self.shuffle_order.clear();
        self.shuffle_pos = 0;
        self.shuffle_key = None;
    }

    fn upcoming_index(&mut self, current: usize, queue_len: usize, auto: bool) -> Option<usize> {
        if queue_len == 0 {
            return None;
        }
        if auto && self.repeat == RepeatMode::One {
            return Some(current);
        }
        if let Some(next) =
            pending_play_next_index(&mut self.forced_next_remaining, current, queue_len)
        {
            return Some(next);
        }
        if self.shuffle {
            if queue_len == 1 {
                return Some(0);
            }
            return Some(self.shuffle_next_index(current, queue_len));
        }
        if current + 1 < queue_len {
            Some(current + 1)
        } else {
            match self.repeat {
                RepeatMode::All => Some(0),
                _ => None,
            }
        }
    }

    fn queue_next(&mut self) {
        if self.pending_next.is_some() || self.stop_after_current {
            return;
        }
        let Some(queue) = self.active_queue() else {
            return;
        };
        let len = queue.songs.len();
        let current = queue.index;
        let next = self.upcoming_index(current, len, true);
        if let Some(next_index) = next {
            if let Some(key) = self.active_queue().and_then(|q| q.songs.get(next_index)) {
                if let Some(song) = self.song_by_key(key) {
                    let path = song.path.clone();
                    if self.is_remote_key(key) && !path.is_file() {
                        return;
                    }
                    if self.ensure_audio() {
                        if let Some(audio) = &mut self.audio {
                            if matches!(audio.append_next(&path), Ok(true)) {
                                self.pending_next = Some(next_index);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn play_context(&mut self, keys: Vec<String>, index: usize, name: &str) {
        let searched = self.search.trim().to_owned();
        if !searched.is_empty() {
            self.record_search(&searched);
        }
        self.clear_stop_after_current();
        self.forced_next_remaining = 0;
        let existing: Vec<String> = keys
            .iter()
            .filter(|key| self.song_by_key(key).is_some())
            .cloned()
            .collect();
        if existing.is_empty() {
            return;
        }
        let index = index.min(existing.len() - 1);
        let mut use_existing = None;
        if let Some(queue) = self.active_queue() {
            if queue.name == name && queue.songs == existing {
                use_existing = Some(queue.id);
            }
        }
        let queue_id = if let Some(id) = use_existing {
            id
        } else {
            let mut candidate = name.trim().to_owned();
            if candidate.is_empty() {
                candidate = self.t("New queue", "新队列").to_owned();
            }
            let base = candidate.clone();
            let mut suffix = 2;
            while self.state.queues.iter().any(|q| q.name == candidate) {
                candidate = format!("{base} {suffix}");
                suffix += 1;
            }
            self.create_or_replace_queue(&candidate, existing, ConflictPolicy::Replace)
        };
        self.state.active_queue = queue_id;
        self.start_index(index, 0.0);
    }

    /// Starts a list with shuffle already on. The first track is random too;
    /// otherwise every shuffle session would begin on row one even though the
    /// following order differs.
    pub fn play_shuffled_context(&mut self, keys: Vec<String>, name: &str) {
        let keys: Vec<String> = keys
            .into_iter()
            .filter(|key| self.song_by_key(key).is_some())
            .collect();
        let keys = dedupe_songs(keys);
        if keys.is_empty() {
            return;
        }
        self.enable_shuffle();
        let start = self.next_random(keys.len());
        self.play_context(keys, start, name);
    }

    pub fn play_active_queue_at(&mut self, index: usize) {
        self.clear_stop_after_current();
        self.forced_next_remaining = 0;
        if self.active_queue().is_some() {
            self.start_index(index, 0.0);
        }
    }

    fn start_index(&mut self, index: usize, position: f64) {
        let previous_index = self.active_queue().map(|queue| queue.index);
        let was_playing = self.playing;
        let Some(queue) = self.active_queue() else {
            return;
        };
        let queue_len = queue.songs.len();
        if queue_len == 0 {
            return;
        }
        let index = index.min(queue_len - 1);
        let key = queue.songs[index].clone();
        let Some(song) = self.song_by_key(&key).cloned() else {
            return;
        };
        let remote = self.is_remote_key(&key);
        let duration = song.duration;
        let path = song.path.clone();
        let media_id = self.remote_media_id(&key);
        let position = position.clamp(0.0, (duration - 0.15).max(0.0));
        let path_ready = !path.as_os_str().is_empty() && path.is_file();
        if let Some(pending) = self.lan_pending_media {
            if !remote || media_id != Some(pending) || !path_ready {
                self.lan_pending_media = None;
                self.lan.cancel_download(pending);
            }
        }
        if self
            .current_key
            .as_deref()
            .is_some_and(|current| self.is_remote_key(current))
        {
            self.lan_finish_play_instance();
        }
        self.forced_next_remaining = match previous_index {
            Some(previous) => consume_play_next(self.forced_next_remaining, previous, index),
            None => 0,
        };
        self.sync_shuffle_position(index, queue_len);
        if remote && !path_ready {
            if let Some(media_id) = media_id {
                self.lan_begin_remote_load(index, key, media_id);
            } else {
                self.notify(
                    self.t(
                        "This song is no longer on the phone",
                        "手机曲库中已没有这首歌",
                    )
                    .to_owned(),
                );
            }
            return;
        }
        self.current_key = Some(key.clone());
        self.pending_next = None;
        self.ab_loop = None;
        self.counted_current = false;
        self.lyrics = None;
        self.lyrics_for = None;
        self.last_play_pos = position;
        self.last_pos_save = Instant::now();

        if !self.ensure_audio() {
            return;
        }
        let volume = self.effective_volume();
        let speed = self.state.settings.playback_speed.clamp(0.5, 3.0);
        let mut error = None;
        if let Some(audio) = &mut self.audio {
            if let Err(err) = audio.play(&path, position, volume, speed) {
                error = Some(err);
            } else {
                audio.set_speed(speed);
            }
        }
        if let Some(error) = error {
            self.notify(error);
            self.playing = false;
            return;
        }
        self.playing = true;
        // Starting a new track is an explicit play action even when the
        // previous track was paused. Make sure the new sink is not left in
        // the old sink's paused state.
        if let Some(audio) = &self.audio {
            audio.resume();
        }
        // `MusicService.W` resume path: `ac.e0(k_b_fdid, 1)` starts a fade-in.
        // Only a start from a paused state fades; auto-advance (`MusicService.V`)
        // has no `ac.e0`/`ac.M` call. A track started from paused begins at
        // volume 0 and ramps like `ub.run`.
        let fade_in = self.state.settings.fade_in_ms.min(FADE_MAX_MS);
        if fade_in > 0 && !was_playing {
            if let Some(audio) = &mut self.audio {
                audio.set_volume(0.0);
            }
            self.start_play_fade(FadeKind::In, fade_in);
        } else {
            self.fade = None;
        }
        if let Some(queue) = self.state.active_queue_mut() {
            queue.index = index;
            queue.position = position;
            queue.updated = now_secs();
        }
        self.last_save = Instant::now();
        self.dirty = true;
        if self.sleep_fade && self.sleep_songs_left == Some(1) {
            self.begin_sleep_fade();
        }
        if !remote {
            if let Some(extra) = self.state.songs.get_mut(&key) {
                extra.last_position = position;
                extra.last_played = Some(now_secs());
            }
            if let Some(song) = self.songs.iter_mut().find(|s| s.key == key) {
                song.last_played = Some(now_secs());
            }
        }
        if self.state.settings.gapless && position < 0.1 {
            self.queue_next();
        }
        if remote {
            self.lan_on_remote_play_started(&key);
        }
        self.song_display_rev = self.song_display_rev.wrapping_add(1);
    }

    pub fn toggle_play(&mut self) {
        if self.playing {
            if self
                .current_key
                .as_deref()
                .is_some_and(|key| self.is_remote_key(key))
            {
                self.lan_flush_listen_checkpoint();
            }
            // `MusicService.W` pause path: `ac.M(k_b_fdod, 2, null)`.
            // A positive fade duration ramps the volume down first and pauses
            // when `vb.run` reaches the end; 0 pauses at once.
            let fade_out = self.state.settings.fade_out_ms.min(FADE_MAX_MS);
            if fade_out > 0 && self.audio.is_some() {
                self.start_play_fade(FadeKind::Out, fade_out);
                self.playing = false;
                let position = self.position();
                if let Some(queue) = self.state.active_queue_mut() {
                    queue.position = position;
                }
                self.save_now();
            } else {
                self.pause_now();
            }
            return;
        }
        // Pressing play during a fade-out cancels it (`ac.e0` clears `j`).
        self.fade = None;
        if self.current_key.is_none() && !self.songs.is_empty() {
            let keys: Vec<String> = self.songs.iter().map(|s| s.key.clone()).collect();
            let name = self.t("All songs", "所有歌曲").to_owned();
            self.play_context(keys, 0, &name);
            return;
        }
        let Some(queue) = self.active_queue() else {
            if !self.songs.is_empty() {
                let keys: Vec<String> = self.songs.iter().map(|s| s.key.clone()).collect();
                let name = self.t("All songs", "所有歌曲").to_owned();
                self.play_context(keys, 0, &name);
            }
            return;
        };
        let index = queue.index.min(queue.songs.len().saturating_sub(1));
        let mut position = queue.position;
        let duration = self.duration();
        if duration > 0.0 && position >= duration - 0.5 {
            position = 0.0;
        }
        let audio_loaded = self
            .audio
            .as_ref()
            .map(|audio| audio.loaded() && !audio.is_empty())
            .unwrap_or(false);
        if audio_loaded {
            let fade_in = self.state.settings.fade_in_ms.min(FADE_MAX_MS);
            let volume = self.effective_volume();
            if let Some(audio) = &mut self.audio {
                audio.resume();
                if fade_in == 0 {
                    audio.set_volume(volume);
                }
            }
            self.playing = true;
            if fade_in > 0 {
                self.start_play_fade(FadeKind::In, fade_in);
            } else {
                self.fade = None;
            }
            if self.state.settings.gapless {
                self.queue_next();
            }
        } else {
            self.start_index(index, position);
        }
    }

    fn start_play_fade(&mut self, kind: FadeKind, duration_ms: u32) {
        let duration_ms = duration_ms.min(FADE_MAX_MS);
        if duration_ms == 0 {
            self.fade = None;
            return;
        }
        let start_volume = self
            .audio
            .as_ref()
            .map(|audio| audio.volume())
            .unwrap_or(0.0);
        self.fade = Some(PlayFade {
            started: Instant::now(),
            duration_ms,
            kind,
            start_volume,
        });
    }

    /// A tick of `vb.run` / `ub.run`: 100 ms per step, integer volume units
    /// 0…100 in the target; `q60.E()` reads the level and `q60.b0()` writes it.
    fn update_play_fade(&mut self) {
        let Some(fade) = self.fade else {
            return;
        };
        let elapsed = fade.started.elapsed().as_millis().min(u32::MAX as u128) as u32;
        let base = self.effective_volume();
        let current = self
            .audio
            .as_ref()
            .map(|audio| audio.volume())
            .unwrap_or(base);
        // `ub.run` sleeps 300 ms before its first fade-in step when the
        // duration is odd; `vb.run` always sleeps 100 ms. Each thread then
        // runs `duration/100` steps of 100 ms.
        let steps = (fade.duration_ms / 100).max(1);
        let done_ms = match fade.kind {
            FadeKind::In => {
                let first = if fade.duration_ms % 2 == 1 { 300 } else { 100 };
                first + steps * 100
            }
            FadeKind::Out => 100 + steps * 100,
        };
        let done = elapsed >= done_ms;
        match fade.kind {
            FadeKind::In => {
                let level = base * fade_in_level(fade.duration_ms, elapsed);
                if level > current {
                    if let Some(audio) = &mut self.audio {
                        audio.set_volume(level);
                    }
                }
                if done {
                    if let Some(audio) = &mut self.audio {
                        audio.set_volume(base);
                    }
                    self.fade = None;
                }
            }
            FadeKind::Out => {
                let level = fade_out_level(fade.start_volume, fade.duration_ms, elapsed);
                if level < current {
                    if let Some(audio) = &mut self.audio {
                        audio.set_volume(level);
                    }
                }
                if done {
                    // The target leaves the player at the faded level and
                    // pauses once the ramp is over.
                    if let Some(audio) = &mut self.audio {
                        audio.set_volume(0.0);
                        audio.pause();
                    }
                    self.fade = None;
                    self.playing = false;
                    let position = self.position();
                    if let Some(queue) = self.state.active_queue_mut() {
                        queue.position = position;
                    }
                    self.save_now();
                }
            }
        }
    }

    fn pause_now(&mut self) {
        if self
            .current_key
            .as_deref()
            .is_some_and(|key| self.is_remote_key(key))
        {
            self.lan_flush_listen_checkpoint();
        }
        if let Some(audio) = &self.audio {
            audio.pause();
        }
        self.playing = false;
        self.fade = None;
        let position = self.position();
        if let Some(queue) = self.state.active_queue_mut() {
            queue.position = position;
        }
        self.save_now();
    }

    pub fn next_track(&mut self, auto: bool) {
        if !auto {
            self.clear_stop_after_current();
        }
        let Some((len, current)) = self.active_queue().map(|q| (q.songs.len(), q.index)) else {
            return;
        };
        if len == 0 {
            return;
        }
        let current = current.min(len - 1);
        if auto && self.repeat == RepeatMode::One {
            self.start_index(current, 0.0);
            return;
        }
        if let Some(next) = self.upcoming_index(current, len, auto) {
            self.start_index(next, 0.0);
            return;
        }
        if self.state.settings.jump_queues && self.state.active_queue != crate::lan::LAN_QUEUE_ID {
            if let Some(next_queue) = self.next_queue_id() {
                self.forced_next_remaining = 0;
                self.state.active_queue = next_queue;
                if let Some(q) = self.active_queue() {
                    if !q.songs.is_empty() {
                        let index = q.index.min(q.songs.len() - 1);
                        let position = q.position;
                        self.start_index(index, position);
                        return;
                    }
                }
            }
        }
        if let Some(audio) = &self.audio {
            audio.pause();
        }
        if self
            .current_key
            .as_deref()
            .is_some_and(|key| self.is_remote_key(key))
        {
            self.lan_finish_play_instance();
            self.lan_pending_media = None;
        }
        self.fade = None;
        self.playing = false;
        if let Some(queue) = self.state.active_queue_mut() {
            queue.position = 0.0;
        }
        self.last_play_pos = 0.0;
        self.notify(
            self.t("End of the current queue", "已到队列末尾")
                .to_owned(),
        );
    }

    fn next_queue_id(&self) -> Option<u64> {
        let mut queues: Vec<&Queue> = self
            .state
            .queues
            .iter()
            .filter(|q| !q.songs.is_empty() && q.id != crate::lan::LAN_QUEUE_ID)
            .collect();
        queues.sort_by_key(|q| q.id);
        if queues.is_empty() {
            return None;
        }
        let active_pos = queues.iter().position(|q| q.id == self.state.active_queue);
        let next_pos = active_pos.map(|pos| (pos + 1) % queues.len()).unwrap_or(0);
        Some(queues[next_pos].id)
    }

    pub fn prev_track(&mut self) {
        self.clear_stop_after_current();
        let pos = self.position();
        if !self.state.settings.previous_always && pos > crate::model::PREVIOUS_REPLAY_SECONDS {
            let was_paused = !self.playing;
            self.seek_to(0.0);
            // A skip command is a play action: restarting the current track
            // after pause must resume it instead of leaving the seek silent.
            if was_paused {
                self.toggle_play();
            }
            return;
        }
        let Some((len, current)) = self.active_queue().map(|q| (q.songs.len(), q.index)) else {
            return;
        };
        if len == 0 {
            return;
        }
        let current = current.min(len - 1);
        if self.shuffle {
            let previous = self.shuffle_prev_index(current, len);
            self.forced_next_remaining = 0;
            self.start_index(previous, 0.0);
        } else if current > 0 {
            self.forced_next_remaining = 0;
            self.start_index(current - 1, 0.0);
        } else if self.repeat == RepeatMode::All {
            self.forced_next_remaining = 0;
            self.start_index(len - 1, 0.0);
        } else {
            self.seek_to(0.0);
        }
    }

    pub fn seek_to(&mut self, seconds: f64) {
        if let Some(ab) = self.ab_loop {
            if let Some(b) = ab.b {
                if seconds < ab.a - 0.05 || seconds > b + 0.05 {
                    self.ab_loop = None;
                }
            }
        }
        self.seek_to_inner(seconds);
    }

    /// Used by the loop itself; keeps the markers active.
    fn seek_to_loop_start(&mut self, seconds: f64) {
        self.seek_to_inner(seconds);
    }

    fn seek_to_inner(&mut self, seconds: f64) {
        let duration = self.duration();
        let seconds = seconds.clamp(0.0, (duration - 0.05).max(0.0));
        let was_playing = self.playing;
        if self.pending_next.is_some() {
            let index = self.active_queue().map(|q| q.index).unwrap_or(0);
            self.start_index(index, seconds);
            if !was_playing {
                if let Some(audio) = &self.audio {
                    audio.pause();
                }
                self.fade = None;
                self.playing = false;
            }
            return;
        }
        if let Some(audio) = &self.audio {
            if audio.loaded() {
                audio.seek(seconds);
                self.last_play_pos = seconds;
                if let Some(queue) = self.state.active_queue_mut() {
                    queue.position = seconds;
                }
                self.dirty = true;
                return;
            }
        }
        let Some(queue) = self.active_queue() else {
            return;
        };
        let index = queue.index;
        self.start_index(index, seconds);
        if !was_playing {
            if let Some(audio) = &self.audio {
                audio.pause();
            }
            self.fade = None;
            self.playing = false;
        }
    }

    pub fn seek_fraction(&mut self, fraction: f64) {
        self.seek_to(fraction.clamp(0.0, 1.0) * self.duration());
    }

    pub fn toggle_ab_loop(&mut self) {
        let position = self.position();
        match self.ab_loop {
            None => {
                self.ab_loop = Some(AbLoop {
                    a: position,
                    b: None,
                });
                self.notify(format!(
                    "{} {}",
                    self.t("A set at", "A 点已设在"),
                    format_duration(position)
                ));
            }
            Some(ab) if ab.b.is_none() => {
                if position <= ab.a + 0.25 {
                    self.notify(self.t("Set B later than A", "B 点需要晚于 A 点").to_owned());
                } else {
                    self.ab_loop = Some(AbLoop {
                        a: ab.a,
                        b: Some(position),
                    });
                    self.notify(format!(
                        "A-B {} – {}",
                        format_duration(ab.a),
                        format_duration(position)
                    ));
                }
            }
            Some(_) => {
                self.ab_loop = None;
                self.notify(self.t("A-B loop off", "A-B 循环已关闭").to_owned());
            }
        }
    }

    pub fn clear_ab_loop(&mut self) {
        if self.ab_loop.take().is_some() {
            self.notify(self.t("A-B loop off", "A-B 循环已关闭").to_owned());
        }
    }

    /// One-shot "stop at the end of this song". Enabling it also drops a
    /// gapless preload that is already queued, so the next track cannot start
    /// between the toggle and the end of the current track.
    pub fn toggle_stop_after_current(&mut self) {
        self.stop_after_current = !self.stop_after_current;
        if self.stop_after_current {
            self.drop_queued_next();
            self.notify(
                self.t("Will stop after this song", "本曲结束后停止")
                    .to_owned(),
            );
        } else {
            self.notify(
                self.t("Stop after this song off", "已取消本曲结束后停止")
                    .to_owned(),
            );
        }
    }

    pub fn clear_stop_after_current(&mut self) {
        self.stop_after_current = false;
    }

    fn drop_queued_next(&mut self) {
        if self.pending_next.take().is_none() {
            return;
        }
        let Some(song) = self.current_song().cloned() else {
            return;
        };
        let position = self.position();
        let was_playing = self.playing;
        let volume = self.effective_volume();
        let speed = self.state.settings.playback_speed.clamp(0.5, 3.0);
        let mut error = None;
        if let Some(audio) = &mut self.audio {
            if let Err(err) = audio.play(&song.path, position, volume, speed) {
                error = Some(err);
            } else {
                audio.set_speed(speed);
                if !was_playing {
                    audio.pause();
                }
            }
        }
        if let Some(error) = error {
            self.notify(error);
            self.playing = false;
        }
    }

    fn stop_after_song(&mut self) {
        if let Some(audio) = &self.audio {
            audio.pause();
        }
        if self
            .current_key
            .as_deref()
            .is_some_and(|key| self.is_remote_key(key))
        {
            self.lan_finish_play_instance();
        }
        self.fade = None;
        self.playing = false;
        self.stop_after_current = false;
        let duration = self.duration();
        self.last_play_pos = duration;
        if let Some(queue) = self.state.active_queue_mut() {
            queue.position = duration;
        }
        if let Some(key) = self.current_key.clone() {
            if let Some(extra) = self.state.songs.get_mut(&key) {
                extra.last_position = duration;
            }
            if let Some(song) = self.songs.iter_mut().find(|song| song.key == key) {
                song.last_position = duration;
            }
        }
        self.notify(
            self.t("Stopped after this song", "本曲结束后已停止")
                .to_owned(),
        );
        self.save_now();
    }

    pub fn set_volume(&mut self, value: f32) {
        self.state.settings.volume = value.clamp(0.0, 1.0);
        let vol = self.effective_volume();
        if let Some(audio) = &mut self.audio {
            audio.set_volume(vol);
        }
        self.dirty = true;
    }

    /// Used by the global volume shortcuts. Steps stay at 5%, matching the
    /// practical granularity of the player bar and tray actions.
    pub fn adjust_volume(&mut self, delta: f32) {
        let next = (self.state.settings.volume + delta).clamp(0.0, 1.0);
        self.set_volume(next);
        let percent = (next * 100.0).round() as u32;
        self.notify(format!("{} {percent}%", self.t("Volume", "音量")));
    }

    pub fn toggle_desktop_lyrics(&mut self) {
        self.state.settings.desktop_lyrics = !self.state.settings.desktop_lyrics;
        self.dirty = true;
        desktop::log_line(if self.state.settings.desktop_lyrics {
            "desktop lyrics shown"
        } else {
            "desktop lyrics hidden"
        });
    }

    pub fn toggle_desktop_lyrics_lock(&mut self) {
        self.state.settings.desktop_lyrics_locked = !self.state.settings.desktop_lyrics_locked;
        self.dirty = true;
        desktop::log_line(if self.state.settings.desktop_lyrics_locked {
            "desktop lyrics locked"
        } else {
            "desktop lyrics unlocked"
        });
    }

    pub fn toggle_mini_player(&mut self) {
        self.state.settings.mini_player = !self.state.settings.mini_player;
        self.dirty = true;
        desktop::log_line(if self.state.settings.mini_player {
            "mini player shown"
        } else {
            "mini player hidden"
        });
    }

    pub fn set_speed(&mut self, value: f32) {
        self.state.settings.playback_speed = value.clamp(0.5, 3.0);
        if let Some(audio) = &mut self.audio {
            audio.set_speed(value);
        }
        self.dirty = true;
    }

    /// Turns shuffle on without toggling it off first. Used by the shuffle
    /// buttons that immediately start a shuffled queue.
    pub fn enable_shuffle(&mut self) {
        self.shuffle = true;
        self.state.settings.shuffle = true;
        self.reset_shuffle_cycle();
        self.dirty = true;
        self.save_now();
    }

    pub fn toggle_shuffle(&mut self) {
        self.shuffle = !self.shuffle;
        self.state.settings.shuffle = self.shuffle;
        // Switching either way starts a fresh order and discards the old cursor.
        self.reset_shuffle_cycle();
        if self.shuffle {
            let current = self.active_queue().map(|q| (q.index, q.songs.len()));
            if let Some((index, len)) = current {
                self.ensure_shuffle_order(index, len);
            }
        }
        self.dirty = true;
        self.save_now();
        self.notify(if self.shuffle {
            self.t("Shuffle on", "随机播放已开启").to_owned()
        } else {
            self.t("Shuffle off", "随机播放已关闭").to_owned()
        });
    }

    pub fn cycle_repeat(&mut self) {
        self.repeat = match self.repeat {
            RepeatMode::Off => RepeatMode::All,
            RepeatMode::All => RepeatMode::One,
            RepeatMode::One => RepeatMode::Off,
        };
        self.state.settings.repeat = self.repeat;
        self.dirty = true;
        self.save_now();
    }

    /// One control for all four playback modes. The states are exclusive so
    /// the icon always describes exactly what will happen at the end of the
    /// queue instead of showing shuffle and repeat as unrelated toggles.
    pub fn cycle_playback_mode(&mut self) {
        let mode = PlaybackMode::from_settings(self.shuffle, self.repeat).next();
        let shuffle = mode.shuffle_enabled();
        if self.shuffle != shuffle {
            self.shuffle = shuffle;
            self.reset_shuffle_cycle();
            if shuffle {
                let current = self.active_queue().map(|q| (q.index, q.songs.len()));
                if let Some((index, len)) = current {
                    self.ensure_shuffle_order(index, len);
                }
            }
        }
        self.repeat = mode.repeat_mode();
        self.state.settings.shuffle = self.shuffle;
        self.state.settings.repeat = self.repeat;
        self.dirty = true;
        self.save_now();
        self.notify(
            match mode {
                PlaybackMode::Sequential => self.t("Play in order", "顺序播放"),
                PlaybackMode::LoopAll => self.t("Repeat all", "列表循环"),
                PlaybackMode::RepeatOne => self.t("Repeat one", "单曲循环"),
                PlaybackMode::Shuffle => self.t("Shuffle", "随机播放"),
            }
            .to_owned(),
        );
    }

    pub fn toggle_favorite(&mut self, key: &str) {
        if self.is_remote_key(key) {
            self.notify(
                self.t(
                    "Songs in the phone library are read-only",
                    "手机曲库为只读，不能在电脑端收藏",
                )
                .to_owned(),
            );
            return;
        }
        let now = now_secs();
        let (value, favorite_at) = {
            let extra = self.state.extra_mut(key);
            let next = !extra.favorite;
            let (favorite, at) = next_favorite_state(extra.favorite, extra.favorite_at, next, now);
            extra.favorite = favorite;
            extra.favorite_at = at;
            (favorite, at)
        };
        if let Some(song) = self.songs.iter_mut().find(|s| s.key == key) {
            song.favorite = value;
            song.favorite_at = favorite_sort_time(value, favorite_at, song.added);
        }
        self.song_display_rev = self.song_display_rev.wrapping_add(1);
        self.dirty = true;
        self.notify(if value {
            self.t("Added to favorites", "已加入收藏").to_owned()
        } else {
            self.t("Removed from favorites", "已取消收藏").to_owned()
        });
    }

    pub fn mark_played_if_needed(&mut self) {
        if self.counted_current {
            return;
        }
        let Some((key, duration)) = self
            .current_song()
            .map(|song| (song.key.clone(), song.duration))
        else {
            return;
        };
        if duration <= 1.0 {
            return;
        }
        // `MusicService.p()`: target_ms = duration_ms * percent / 100 - crossfade_ms.
        let threshold = (duration * self.state.settings.min_play_percent as f64 / 100.0
            - self.state.settings.crossfade_seconds as f64)
            .max(0.0);
        if self.position() + 0.2 >= threshold {
            self.counted_current = true;
            if self.is_remote_key(&key) {
                self.lan_mark_counted(&key);
                return;
            }
            let now = now_secs();
            {
                let extra = self.state.extra_mut(&key);
                extra.play_count += 1;
                extra.last_played = Some(now);
            }
            if let Some(song) = self.songs.iter_mut().find(|s| s.key == key) {
                song.play_count += 1;
                song.last_played = Some(now);
            }
            self.song_display_rev = self.song_display_rev.wrapping_add(1);
            self.dirty = true;
        }
    }

    fn update_sleep_timer(&mut self) {
        if let Some(deadline) = self.sleep_deadline {
            if deadline <= Instant::now() {
                // `MusicService.z0(j, wait, fade)` stores `f = wait` and
                // `g = wait && fade`. At the alarm, `a_sltmcl` pauses now,
                // unless wait is on, in which case the current song ends first.
                if self.sleep_wait_till_end && self.playing && self.current_key.is_some() {
                    self.sleep_deadline = None;
                    self.sleep_stop_pending = true;
                    if self.sleep_fade {
                        self.begin_sleep_fade();
                    }
                    self.notify(
                        self.t("Will stop after this song", "本曲结束后停止")
                            .to_owned(),
                    );
                } else {
                    self.stop_for_sleep();
                    return;
                }
            }
        }

        if let Some((started, span)) = self.sleep_fade_from {
            if self.playing && span > 0.0 {
                let elapsed = started.elapsed().as_secs_f32();
                let factor = (1.0 - elapsed / span).clamp(0.0, 1.0);
                let volume = self.effective_volume() * factor;
                if let Some(audio) = &mut self.audio {
                    audio.set_volume(volume);
                }
            }
        }
    }

    /// `dd.l0()` fades over the current song's remaining duration, and skips
    /// the fade when less than `0x3e8` ms (1000 ms) is left.
    fn begin_sleep_fade(&mut self) {
        let remaining = (self.duration() - self.position()).max(0.0);
        if remaining > 1.0 {
            self.sleep_fade_from = Some((Instant::now(), remaining as f32));
        }
    }

    fn clear_sleep_state(&mut self) {
        self.sleep_deadline = None;
        self.sleep_total = 0;
        self.sleep_songs_left = None;
        self.sleep_stop_pending = false;
        self.sleep_fade_from = None;
    }

    fn stop_for_sleep(&mut self) {
        if let Some(audio) = &self.audio {
            audio.pause();
        }
        if self
            .current_key
            .as_deref()
            .is_some_and(|key| self.is_remote_key(key))
        {
            self.lan_finish_play_instance();
        }
        self.fade = None;
        self.playing = false;
        self.clear_sleep_state();
        let volume = self.effective_volume();
        if let Some(audio) = &mut self.audio {
            audio.set_volume(volume);
        }
        self.notify(
            self.t("Stopped by sleep timer", "睡眠定时已暂停播放")
                .to_owned(),
        );
    }

    /// `zy.d(int)` / `MusicService.A0(int, boolean)`: stop after N songs,
    /// with 1..=99 (the dialog clamps the field with `0x63`).
    pub fn set_sleep_songs(&mut self, songs: u32, wait: bool, fade: bool) {
        self.clear_sleep_state();
        let songs = songs.clamp(1, 99);
        self.sleep_wait_till_end = wait;
        self.sleep_fade = fade;
        self.sleep_songs_left = Some(songs);
        self.notify(format!(
            "{} {songs} {}",
            self.t("Sleep timer: stop after", "睡眠定时：播放"),
            self.t("songs", "首后停止")
        ));
        if songs == 1 && fade && self.playing {
            self.begin_sleep_fade();
        }
        self.push_sleep_history_n(songs);
        self.dirty = true;
    }

    /// `zy.a(int, int)`: `h * 0x36ee80 + m * 0xea60 + 0x3e8` ms.
    pub fn set_sleep_time(&mut self, hours: u32, minutes: u32, wait: bool, fade: bool) {
        self.clear_sleep_state();
        self.sleep_wait_till_end = wait;
        self.sleep_fade = fade;
        let seconds = hours as u64 * 3600 + minutes as u64 * 60 + 1;
        if seconds <= 1 {
            return;
        }
        self.sleep_deadline = Some(Instant::now() + Duration::from_secs(seconds));
        self.sleep_total = seconds;
        self.notify(format!(
            "{} {}:{}",
            self.t("Sleep timer set for", "睡眠定时已设为"),
            hours,
            format!("{minutes:02}")
        ));
        self.push_sleep_history_hm(hours, minutes);
        self.dirty = true;
    }

    fn push_sleep_history_hm(&mut self, hours: u32, minutes: u32) {
        let history = &mut self.state.settings.sleep_history_hm;
        history.retain(|entry| *entry != (hours, minutes));
        if history.len() == 5 {
            history.remove(0);
        }
        history.push((hours, minutes));
    }

    fn push_sleep_history_n(&mut self, songs: u32) {
        let history = &mut self.state.settings.sleep_history_n;
        history.retain(|entry| *entry != songs);
        if history.len() == 5 {
            history.remove(0);
        }
        history.push(songs);
    }

    pub fn stop_sleep_timer(&mut self) {
        self.clear_sleep_state();
        let volume = self.effective_volume();
        if let Some(audio) = &mut self.audio {
            audio.set_volume(volume);
        }
        self.notify(self.t("Sleep timer off", "睡眠定时已关闭").to_owned());
    }

    pub fn open_sleep_timer(&mut self) {
        let (hours, minutes) = self
            .state
            .settings
            .sleep_history_hm
            .last()
            .copied()
            .unwrap_or((1, 30));
        let songs = self
            .state
            .settings
            .sleep_history_n
            .last()
            .copied()
            .unwrap_or(10);
        self.modal = Some(Modal::SleepTimer {
            hours,
            minutes,
            songs,
            mode: SleepMode::AfterTime,
            wait_till_end: self.state.settings.sleep_wait_till_end,
            fade: self.state.settings.sleep_fade,
        });
    }

    /// Adds the playback that happened since the previous frame. Using the
    /// position delta instead of wall time keeps seeks and buffering from
    /// inflating the total, and still counts playback while minimised.
    fn track_listening(&mut self, position: f64) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.listen_mark).as_secs_f64();
        let mut added = 0.0f64;
        if elapsed > 0.0 {
            if self.listen_key == self.current_key {
                let advance = position - self.listen_position;
                if advance > 0.0 {
                    let speed = self.state.settings.playback_speed.clamp(0.5, 3.0) as f64;
                    added = elapsed.min(advance / speed + 0.25);
                }
            } else {
                // A track change between samples (for example while the main
                // window was minimised) proves playback kept going. Count the
                // wall time, capped so a suspended machine cannot add hours.
                added = elapsed.min(6.0 * 3600.0);
            }
        }
        self.listen_mark = now;
        self.listen_position = position;
        self.listen_key = self.current_key.clone();

        let remote = self
            .current_key
            .as_deref()
            .is_some_and(|key| self.is_remote_key(key));
        if remote {
            // Phone-library playback is measured in real output milliseconds
            // and reported as cumulative checkpoints; PC-local listening stats
            // stay untouched.
            if self.lan_play_id.is_some() {
                self.lan_play_listened_ms += added.max(0.0) * 1000.0;
                if self.lan_last_checkpoint.elapsed() >= Duration::from_secs(1) {
                    self.lan_flush_listen_checkpoint();
                }
            }
            return;
        }

        self.listen_pending += added;
        while self.listen_pending >= 1.0 {
            self.listen_pending -= 1.0;
            let day = crate::model::listen_day_key();
            *self.state.listen_days.entry(day).or_insert(0) += 1;
            self.dirty = true;
        }
    }

    fn update_playback(&mut self) {
        if !self.playing {
            self.listen_mark = Instant::now();
            self.listen_key = self.current_key.clone();
            if let Some(audio) = &self.audio {
                self.listen_position = audio.position();
            }
            return;
        }
        let Some((len, empty, pos)) = self
            .audio
            .as_ref()
            .map(|audio| (audio.len(), audio.is_empty(), audio.position()))
        else {
            return;
        };
        // Gapless transition: only advance the visible queue when Rodio has
        // actually consumed the queued source. The sink clears its queued
        // flag here, so the next append can succeed. Returning avoids writing
        // the previous track's end position onto the new track.
        let transition_started = if self.pending_next.is_some() {
            self.audio
                .as_mut()
                .map(|audio| audio.take_transition(len))
                .unwrap_or(false)
        } else {
            false
        };
        if let Some(index) = take_pending_transition(&mut self.pending_next, transition_started) {
            let previous_index = self.active_queue().map(|queue| queue.index);
            if self
                .current_key
                .as_deref()
                .is_some_and(|key| self.is_remote_key(key))
            {
                self.lan_finish_play_instance();
            }
            if let Some(queue) = self.state.active_queue_mut() {
                queue.index = index;
                queue.position = 0.0;
                queue.updated = now_secs();
            }
            if let Some(previous) = previous_index {
                self.forced_next_remaining =
                    consume_play_next(self.forced_next_remaining, previous, index);
            }
            let queue_len = self.active_queue().map(|q| q.songs.len()).unwrap_or(0);
            self.sync_shuffle_position(index, queue_len);
            if let Some(key) = self
                .active_queue()
                .and_then(|q| q.songs.get(index))
                .cloned()
            {
                self.current_key = Some(key.clone());
                self.counted_current = false;
                self.lyrics = None;
                self.lyrics_for = None;
                if !self.is_remote_key(&key) {
                    if let Some(extra) = self.state.songs.get_mut(&key) {
                        extra.last_position = 0.0;
                    }
                }
                self.queue_next();
                if self.is_remote_key(&key) {
                    self.lan_on_remote_play_started(&key);
                }
            }
            return;
        }
        if empty {
            if self.stop_after_current {
                self.stop_after_song();
                return;
            }
            // Keep `playing` true across an automatic track change: the target
            // does not fade-in on auto-advance (`MusicService.V` has no
            // `ac.e0`/`ac.M` call). `next_track` clears it if the queue ends.
            // `MusicService.s(ac)`: the songs counter is decremented when a
            // song ends; at 0 the service pauses and shows the sleep message.
            if self.sleep_stop_pending {
                self.stop_for_sleep();
                return;
            }
            if let Some(left) = self.sleep_songs_left {
                if left <= 1 {
                    self.stop_for_sleep();
                    return;
                }
                self.sleep_songs_left = Some(left - 1);
            }
            let repeat_same = self.repeat == RepeatMode::One;
            if repeat_same {
                let index = self.active_queue().map(|q| q.index).unwrap_or(0);
                self.start_index(index, 0.0);
            } else {
                self.next_track(true);
            }
            return;
        }

        if let Some(ab) = self.ab_loop {
            if let Some(target) = ab_loop_target(Some(ab), pos) {
                self.seek_to_loop_start(target);
                return;
            }
        }

        self.last_play_pos = pos;
        self.track_listening(pos);
        if let Some(queue) = self.state.active_queue_mut() {
            queue.position = pos;
        }
        self.mark_played_if_needed();

        if self.last_pos_save.elapsed() > Duration::from_secs(3) {
            self.last_pos_save = Instant::now();
            let key = self.current_key.clone();
            if let Some(key) = key {
                if !self.is_remote_key(&key) {
                    let pos = self.position();
                    if let Some(extra) = self.state.songs.get_mut(&key) {
                        extra.last_position = pos;
                    }
                    if let Some(song) = self.songs.iter_mut().find(|s| s.key == key) {
                        song.last_position = pos;
                    }
                    self.dirty = true;
                }
            }
        }
    }

    pub fn create_or_replace_queue(
        &mut self,
        name: &str,
        songs: Vec<String>,
        policy: ConflictPolicy,
    ) -> u64 {
        let mut name = name.trim().to_owned();
        if name.is_empty() {
            name = self.t("New queue", "新队列").to_owned();
        }
        if let Some(existing_id) = self
            .state
            .queues
            .iter()
            .find(|q| q.id != crate::lan::LAN_QUEUE_ID && q.name == name)
            .map(|q| q.id)
        {
            if let Some(queue) = self.state.queues.iter_mut().find(|q| q.id == existing_id) {
                if is_replace(policy) {
                    queue.songs = dedupe_songs(songs);
                    queue.index = 0;
                    queue.position = 0.0;
                } else {
                    let mut existing: HashSet<String> = queue.songs.iter().cloned().collect();
                    for key in songs {
                        if existing.insert(key.clone()) {
                            queue.songs.push(key);
                        }
                    }
                }
                queue.updated = now_secs();
                return existing_id;
            }
        }
        // A unique name is required for named queues (the runtime phone queue
        // is never treated as a saved queue).
        while self
            .state
            .queues
            .iter()
            .any(|q| q.id != crate::lan::LAN_QUEUE_ID && q.name == name)
        {
            name.push(' ');
            name.push('2');
        }
        let saved_queue_count = self
            .state
            .queues
            .iter()
            .filter(|q| q.id != crate::lan::LAN_QUEUE_ID)
            .count();
        if saved_queue_count >= MAX_QUEUES {
            let victim = self
                .state
                .queues
                .iter()
                .filter(|q| q.id != crate::lan::LAN_QUEUE_ID)
                .min_by_key(|q| q.id)
                .map(|q| q.id);
            if let Some(id) = victim {
                self.state.queues.retain(|q| q.id != id);
                self.notify(format!(
                    "{} {}",
                    self.t(
                        "Queue limit reached. Removed an older queue.",
                        "队列数量已达上限，已移除较旧队列"
                    ),
                    MAX_QUEUES
                ));
            }
        }
        let id = self.state.alloc_id();
        self.state.queues.push(Queue {
            id,
            name,
            songs: dedupe_songs(songs),
            index: 0,
            position: 0.0,
            updated: now_secs(),
        });
        self.dirty = true;
        id
    }

    pub fn new_queue_dialog(&mut self) {
        self.modal = Some(Modal::NewQueue {
            name: String::new(),
            songs: self.selected_or_current_keys(),
        });
    }

    pub fn selected_or_current_keys(&self) -> Vec<String> {
        if !self.selected.is_empty() {
            return self.selected.iter().cloned().collect();
        }
        if self.state.active_queue == crate::lan::LAN_QUEUE_ID {
            return Vec::new();
        }
        self.active_queue()
            .map(|q| q.songs.clone())
            .unwrap_or_default()
    }

    pub fn switch_queue(&mut self, id: u64, resume: bool) {
        self.forced_next_remaining = 0;
        let old_position = self.position();
        if let Some(old) = self.state.active_queue_mut() {
            old.position = old_position;
        }
        let Some(queue) = self.state.queue_by_id(id) else {
            return;
        };
        let index = queue.index;
        let position = queue.position;
        let empty = queue.songs.is_empty();
        let current = queue.songs.get(index).cloned();
        self.state.active_queue = id;
        self.pending_next = None;
        if empty {
            self.notify(self.t("This queue is empty", "这个队列是空的").to_owned());
            self.current_key = None;
            self.playing = false;
            return;
        }
        if resume {
            self.start_index(index, position);
        } else {
            self.current_key = current;
            self.playing = false;
            self.fade = None;
            if let Some(audio) = &mut self.audio {
                audio.stop();
            }
        }
        self.dirty = true;
        self.save_now();
    }

    pub fn delete_queue(&mut self, id: u64) {
        if id == crate::lan::LAN_QUEUE_ID {
            return;
        }
        self.forced_next_remaining = 0;
        self.state.queues.retain(|q| q.id != id);
        if self.state.active_queue == id {
            self.state.active_queue = self
                .state
                .queues
                .iter()
                .find(|q| q.id != crate::lan::LAN_QUEUE_ID)
                .map(|q| q.id)
                .unwrap_or(0);
            self.playing = false;
            self.pending_next = None;
            self.fade = None;
            if let Some(audio) = &mut self.audio {
                audio.stop();
            }
        }
        self.dirty = true;
        self.save_now();
    }

    pub fn rename_playlist(&mut self, id: u64, name: String) {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        if self
            .state
            .playlists
            .iter()
            .any(|p| p.id != id && p.name.eq_ignore_ascii_case(&name))
        {
            self.notify(
                self.t("A playlist with this name already exists", "已存在同名歌单")
                    .to_owned(),
            );
            return;
        }
        if let Some(playlist) = self.state.playlists.iter_mut().find(|p| p.id == id) {
            playlist.name = name;
            playlist.updated = now_secs();
        }
        self.dirty = true;
        self.save_now();
    }

    pub fn rename_queue(&mut self, id: u64, name: String) {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        if self
            .state
            .queues
            .iter()
            .any(|q| q.id != id && q.name == name)
        {
            self.notify(
                self.t("A queue with this name already exists", "已存在同名队列")
                    .to_owned(),
            );
            return;
        }
        if let Some(queue) = self.state.queues.iter_mut().find(|q| q.id == id) {
            queue.name = name;
            queue.updated = now_secs();
        }
        self.dirty = true;
        self.save_now();
    }

    /// Removes one song from the library. When `delete_file` is true the audio
    /// file is permanently deleted first; a failed delete leaves the library
    /// untouched. Keeping the file records the key so automatic scans skip it
    /// until the user restores removed songs.
    pub fn delete_song(&mut self, key: &str, delete_file: bool) {
        let Some(song) = self.songs.iter().find(|song| song.key == key).cloned() else {
            return;
        };
        let had_queued_next = self.pending_next.is_some();
        if had_queued_next {
            self.drop_queued_next();
        }
        if delete_file {
            match std::fs::remove_file(&song.path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    if had_queued_next && self.playing && self.state.settings.gapless {
                        self.queue_next();
                    }
                    self.notify(format!(
                        "{}: {error}",
                        self.t("Could not delete the local file", "无法删除本地文件")
                    ));
                    return;
                }
            }
        }
        let was_current = self.current_key.as_deref() == Some(key);
        let was_playing = self.playing;
        let active_was_current = self
            .active_queue()
            .is_some_and(|queue| queue.songs.get(queue.index).is_some_and(|item| item == key));
        if was_current {
            self.forced_next_remaining = 0;
            self.pending_next = None;
            self.fade = None;
            self.ab_loop = None;
            self.lyrics = None;
            self.lyrics_for = None;
            self.playing = false;
            if let Some(audio) = &mut self.audio {
                audio.stop();
            }
        }
        self.songs.retain(|song| song.key != key);
        let active_next_index = remove_song_references(&mut self.state, key, active_was_current);
        self.forced_next_remaining = 0;
        self.selected.remove(key);
        if delete_file {
            self.state.songs.remove(key);
            self.state.removed_songs.retain(|item| item != key);
            self.lyrics_status.remove(key);
            self.lyrics_search_hits.remove(key);
            self.lyrics_inflight.remove(key);
            self.lyrics_fetch_cache.remove(key);
            self.cover_cache.clear();
            self.cover_palette_cache.clear();
        } else if !self.state.removed_songs.iter().any(|item| item == key) {
            self.state.removed_songs.push(key.to_owned());
        }
        self.rebuild_groups();
        let roots: Vec<PathBuf> = self
            .state
            .library_roots
            .iter()
            .map(|root| canonical_clean(&PathBuf::from(root)))
            .collect();
        self.folders = FolderIndex::build(&self.songs, &roots);
        library::save_library_cache(&self.state.library_roots, &self.songs);
        if was_current {
            self.current_key = None;
            self.last_play_pos = 0.0;
            self.counted_current = false;
            if let Some(index) = active_next_index {
                if was_playing {
                    self.start_index(index, 0.0);
                } else if let Some(next_key) = self
                    .active_queue()
                    .and_then(|queue| queue.songs.get(index))
                    .cloned()
                {
                    self.current_key = Some(next_key);
                }
            }
        } else if self
            .current_key
            .as_ref()
            .is_some_and(|current| !self.songs.iter().any(|song| &song.key == current))
        {
            self.current_key = self
                .active_queue()
                .and_then(|queue| queue.songs.get(queue.index).cloned())
                .or_else(|| self.songs.first().map(|song| song.key.clone()));
        }
        if !was_current && was_playing && self.state.settings.gapless {
            self.queue_next();
        }
        self.dirty = true;
        self.save_now();
        let title = song.display_title().to_owned();
        if delete_file {
            self.notify(format!("{} {}", self.t("Deleted", "已删除"), title));
        } else {
            self.notify(format!("{} {}", self.t("Removed", "已移除"), title));
        }
    }

    pub fn restore_removed_songs(&mut self) {
        if self.state.removed_songs.is_empty() {
            return;
        }
        self.state.removed_songs.clear();
        self.mark_dirty();
        self.save_now();
        self.start_scan();
        self.notify(
            self.t("Removed songs restored", "已恢复已移除的歌曲")
                .to_owned(),
        );
    }

    pub fn remove_from_queue(&mut self, id: u64, key: &str) {
        if id == self.state.active_queue {
            self.forced_next_remaining = 0;
        }
        if let Some(queue) = self.state.queues.iter_mut().find(|q| q.id == id) {
            if let Some(pos) = queue.songs.iter().position(|k| k == key) {
                queue.songs.remove(pos);
                if pos < queue.index {
                    queue.index = queue.index.saturating_sub(1);
                }
                if queue.index >= queue.songs.len() {
                    queue.index = queue.songs.len().saturating_sub(1);
                }
                queue.updated = now_secs();
            }
        }
        self.dirty = true;
    }

    pub fn move_in_queue(&mut self, id: u64, from: usize, to: usize) {
        if id == self.state.active_queue {
            self.forced_next_remaining = 0;
        }
        if let Some(queue) = self.state.queues.iter_mut().find(|q| q.id == id) {
            if from < queue.songs.len() {
                let current_key = queue.songs.get(queue.index).cloned();
                let item = queue.songs.remove(from);
                let to = to.min(queue.songs.len());
                queue.songs.insert(to, item);
                if let Some(key) = current_key {
                    if let Some(index) = queue.songs.iter().position(|k| k == &key) {
                        queue.index = index;
                    }
                }
                queue.updated = now_secs();
            }
        }
        self.dirty = true;
    }

    pub fn switch_eq_device(&mut self, device: DeviceProfile) {
        self.state.settings.eq_device = device;
        let mut profile = self.state.eq_profile(device);
        profile.enabled = self.state.settings.eq_enabled;
        profile.touch();
        self.active_eq = profile.clone();
        if let Ok(mut guard) = self.eq_shared.write() {
            *guard = profile.clone();
        }
        self.state.set_eq_profile(device, profile);
        self.dirty = true;
    }

    pub fn set_eq_profile(&mut self, mut profile: EqProfile) {
        profile.enabled = self.state.settings.eq_enabled;
        profile.touch();
        self.active_eq = profile.clone();
        self.state
            .set_eq_profile(self.state.settings.eq_device, profile.clone());
        if let Ok(mut guard) = self.eq_shared.write() {
            *guard = profile;
        }
        self.dirty = true;
    }

    pub fn set_eq_enabled(&mut self, enabled: bool) {
        self.state.settings.eq_enabled = enabled;
        self.active_eq.enabled = enabled;
        self.active_eq.touch();
        self.state
            .set_eq_profile(self.state.settings.eq_device, self.active_eq.clone());
        if let Ok(mut guard) = self.eq_shared.write() {
            *guard = self.active_eq.clone();
        }
        self.dirty = true;
    }

    pub fn load_playlist_into_queue(&mut self, queue_id: u64, playlist_id: u64) {
        let Some(playlist) = self.state.playlist_by_id(playlist_id) else {
            return;
        };
        let songs = playlist.songs.clone();
        let policy = self.state.settings.queue_conflict;
        if queue_id == self.state.active_queue {
            self.forced_next_remaining = 0;
        }
        if let Some(queue) = self.state.queues.iter_mut().find(|q| q.id == queue_id) {
            match policy {
                ConflictPolicy::Replace => {
                    queue.songs = dedupe_songs(songs);
                    queue.index = 0;
                    queue.position = 0.0;
                }
                ConflictPolicy::Merge => {
                    let mut existing: HashSet<String> = queue.songs.iter().cloned().collect();
                    for key in songs {
                        if existing.insert(key.clone()) {
                            queue.songs.push(key);
                        }
                    }
                }
            }
            queue.updated = now_secs();
        }
        self.dirty = true;
        self.notify(
            self.t("Playlist loaded into queue", "歌单已装载到队列")
                .to_owned(),
        );
    }

    /// Inserts a song at the end of the pending "Play next" block right behind
    /// the current track, so repeated calls keep FIFO order before the normal
    /// queue (and before shuffle resumes). When there is no playable queue yet,
    /// starts playing the song immediately instead.
    pub fn play_next(&mut self, key: &str) -> bool {
        if self.song_by_key(key).is_none() {
            return false;
        }
        let target_remote = self.is_remote_key(key);
        if self.active_queue().is_some()
            && (self.state.active_queue == crate::lan::LAN_QUEUE_ID) != target_remote
        {
            self.notify(
                self.t(
                    "The phone queue and local queues stay separate",
                    "手机曲库与本地曲库使用独立队列，不能互相插队",
                )
                .to_owned(),
            );
            return false;
        }
        let active = self
            .active_queue()
            .map(|queue| (queue.songs.len(), queue.index));
        match active {
            Some((len, index)) if len > 0 => {
                if self.pending_next.is_some() {
                    self.drop_queued_next();
                }
                let available = len.saturating_sub(index.saturating_add(1));
                let pending = self.forced_next_remaining.min(available);
                {
                    let Some(queue) = self.state.active_queue_mut() else {
                        return false;
                    };
                    insert_after_pending(queue, key.to_owned(), pending, now_secs());
                }
                self.forced_next_remaining = pending + 1;
                self.dirty = true;
                if self.playing && self.state.settings.gapless {
                    self.queue_next();
                }
                self.notify(self.t("Will play next", "将在下一首播放").to_owned());
                true
            }
            Some(_) => {
                if let Some(queue) = self.state.active_queue_mut() {
                    queue.songs.push(key.to_owned());
                    queue.index = 0;
                    queue.position = 0.0;
                    queue.updated = now_secs();
                }
                self.forced_next_remaining = 0;
                self.dirty = true;
                self.clear_stop_after_current();
                self.start_index(0, 0.0);
                true
            }
            None => {
                let default_name = self.t("Play queue", "播放队列").to_owned();
                append_to_active_queue_state(
                    &mut self.state,
                    vec![key.to_owned()],
                    &default_name,
                    now_secs(),
                );
                self.forced_next_remaining = 0;
                self.dirty = true;
                self.clear_stop_after_current();
                self.start_index(0, 0.0);
                true
            }
        }
    }

    /// Appends [keys] to the current playback queue, matching Android's
    /// one-tap add-to-queue: no auto-play, no queue switch and duplicates are
    /// kept. Creates a plain active queue only when none exists yet.
    pub fn add_to_active_queue(&mut self, keys: Vec<String>) -> usize {
        if self.state.active_queue == crate::lan::LAN_QUEUE_ID {
            self.notify(
                self.t(
                    "The phone queue and local queues stay separate",
                    "手机曲库与本地曲库使用独立队列，不能互相加入",
                )
                .to_owned(),
            );
            return 0;
        }
        let valid: Vec<String> = keys
            .into_iter()
            .filter(|key| self.song_by_key(key).is_some() && !self.is_remote_key(key))
            .collect();
        if valid.is_empty() {
            return 0;
        }
        let default_name = self.t("Play queue", "播放队列").to_owned();
        let (added, evicted_oldest) =
            append_to_active_queue_state(&mut self.state, valid, &default_name, now_secs());
        self.dirty = true;
        if evicted_oldest {
            self.notify(format!(
                "{} {}",
                self.t(
                    "Queue limit reached. Removed an older queue.",
                    "队列数量已达上限，已移除较旧队列"
                ),
                MAX_QUEUES
            ));
        }
        let message = if added == 1 {
            self.t("Added to queue", "已加入队列").to_owned()
        } else {
            format!(
                "{} {}",
                added,
                self.t("songs added to queue", "首歌曲已加入队列")
            )
        };
        self.notify(message);
        added
    }

    pub fn open_add_to_playlist(&mut self, keys: Vec<String>) {
        let keys: Vec<String> = keys
            .into_iter()
            .filter(|key| !self.is_remote_key(key))
            .collect();
        if keys.is_empty() {
            self.notify(
                self.t(
                    "Songs in the phone library cannot be added to local playlists",
                    "手机曲库为只读，不能加入电脑本地歌单",
                )
                .to_owned(),
            );
            return;
        }
        let favorite = keys
            .iter()
            .all(|key| self.song_by_key(key).is_some_and(|song| song.favorite));
        self.modal = Some(Modal::AddToPlaylist {
            keys,
            selected: Vec::new(),
            favorite,
            new_name: String::new(),
        });
    }

    pub fn open_add_songs_to_playlist(&mut self, playlist_id: u64) {
        self.modal = Some(Modal::AddSongsToPlaylist {
            playlist_id,
            query: String::new(),
            selected: Vec::new(),
        });
    }

    pub fn create_playlist(&mut self, name: String, songs: Vec<String>) {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        if self
            .state
            .playlists
            .iter()
            .any(|p| p.name.eq_ignore_ascii_case(&name))
        {
            self.notify(
                self.t("A playlist with this name already exists", "已存在同名歌单")
                    .to_owned(),
            );
            return;
        }
        let id = self.state.alloc_id();
        let now = now_secs();
        self.state.playlists.push(Playlist {
            id,
            name,
            songs: dedupe_songs(songs),
            created: now,
            updated: now,
        });
        self.dirty = true;
        self.save_now();
    }

    pub fn add_to_playlist(&mut self, id: u64, keys: Vec<String>) -> usize {
        let valid: Vec<String> = keys
            .into_iter()
            .filter(|key| self.song_by_key(key).is_some())
            .collect();
        let mut added = 0;
        if let Some(playlist) = self.state.playlists.iter_mut().find(|p| p.id == id) {
            let mut existing: HashSet<String> = playlist.songs.iter().cloned().collect();
            for key in valid {
                if existing.insert(key.clone()) {
                    playlist.songs.push(key.clone());
                    added += 1;
                }
            }
            playlist.updated = now_secs();
        }
        self.dirty = true;
        added
    }

    pub fn set_favorite_keys(&mut self, keys: &[String], favorite: bool) {
        let now = now_secs();
        for key in keys {
            let (value, favorite_at) = {
                let extra = self.state.extra_mut(key);
                let (value, at) =
                    next_favorite_state(extra.favorite, extra.favorite_at, favorite, now);
                extra.favorite = value;
                extra.favorite_at = at;
                (value, at)
            };
            if let Some(song) = self.songs.iter_mut().find(|song| song.key == *key) {
                song.favorite = value;
                song.favorite_at = favorite_sort_time(value, favorite_at, song.added);
            }
        }
        self.song_display_rev = self.song_display_rev.wrapping_add(1);
        self.dirty = true;
    }

    pub fn remove_from_playlist(&mut self, id: u64, key: &str) {
        if let Some(playlist) = self.state.playlists.iter_mut().find(|p| p.id == id) {
            playlist.songs.retain(|k| k != key);
            playlist.updated = now_secs();
        }
        self.dirty = true;
    }

    pub fn move_in_playlist(&mut self, id: u64, from: usize, to: usize) {
        if let Some(playlist) = self.state.playlists.iter_mut().find(|p| p.id == id) {
            if from < playlist.songs.len() {
                let item = playlist.songs.remove(from);
                let to = to.min(playlist.songs.len());
                playlist.songs.insert(to, item);
                playlist.updated = now_secs();
            }
        }
        self.dirty = true;
    }

    pub fn delete_playlist(&mut self, id: u64) {
        self.state.playlists.retain(|p| p.id != id);
        if matches!(self.detail, Some(DetailPage::Playlist(pid)) if pid == id) {
            self.detail = None;
            self.page = Page::Playlists;
        }
        self.dirty = true;
        self.save_now();
    }

    pub fn set_tags(&mut self, keys: Vec<String>, fields: TagEditorState) {
        let now = now_secs();
        for key in &keys {
            let extra = self.state.extra_mut(key);
            if !fields.title.trim().is_empty() {
                extra.title = Some(fields.title.trim().to_owned());
            }
            if !fields.artist.trim().is_empty() {
                extra.artist = Some(fields.artist.trim().to_owned());
            }
            if !fields.album.trim().is_empty() {
                extra.album = Some(fields.album.trim().to_owned());
            }
            if !fields.genre.trim().is_empty() {
                extra.genre = Some(fields.genre.trim().to_owned());
            }
            if !fields.year.trim().is_empty() {
                extra.year = Some(fields.year.trim().to_owned());
            }
            if !fields.track.trim().is_empty() {
                extra.track = fields.track.trim().parse().ok();
            }
            if let Some(cover) = &fields.cover {
                extra.cover = Some(cover.clone());
            }
            extra.last_played = extra.last_played.or(Some(now));
        }
        for song in &mut self.songs {
            if !keys.contains(&song.key) {
                continue;
            }
            if let Some(extra) = self.state.songs.get(&song.key) {
                if let Some(value) = &extra.title {
                    song.title = value.clone();
                }
                if let Some(value) = &extra.artist {
                    song.artist = value.clone();
                }
                if let Some(value) = &extra.album {
                    song.album = value.clone();
                }
                if let Some(value) = &extra.genre {
                    song.genre = value.clone();
                }
                if let Some(value) = &extra.year {
                    song.year = value.clone();
                }
                if let Some(value) = extra.track {
                    song.track = value;
                }
                if let Some(value) = &extra.cover {
                    song.cover_path = Some(PathBuf::from(value));
                }
                song.favorite = extra.favorite;
                song.favorite_at =
                    favorite_sort_time(extra.favorite, extra.favorite_at, song.added);
            }
        }
        self.cover_cache.clear();
        self.rebuild_groups();
        self.dirty = true;
        self.save_now();
        self.notify(self.t("Tags updated", "标签已更新").to_owned());
    }

    pub fn lyrics_offset_for(&self, key: &str) -> i64 {
        if self.is_remote_key(key) {
            return *self.lan_lyrics_offset.get(key).unwrap_or(&0);
        }
        self.state.extra(key).lyrics_offset_ms
    }

    /// Positive values delay the lyrics. The value is stored per song, so
    /// different masters can keep different timing corrections. Remote songs
    /// keep the adjustment only for the current PC session.
    pub fn set_lyrics_offset(&mut self, key: &str, offset_ms: i64) {
        let cleaned = library::clamp_lyrics_offset(offset_ms);
        if self.is_remote_key(key) {
            self.lan_lyrics_offset.insert(key.to_owned(), cleaned);
            return;
        }
        if self.state.extra(key).lyrics_offset_ms == cleaned {
            return;
        }
        self.state.extra_mut(key).lyrics_offset_ms = cleaned;
        self.mark_dirty();
    }

    pub fn save_lyrics_for(&mut self, key: &str, text: String) {
        if self.is_remote_key(key) {
            self.notify(
                self.t(
                    "Lyrics from the phone cannot be edited on this computer",
                    "手机曲库的歌词不能在电脑端修改",
                )
                .to_owned(),
            );
            return;
        }
        let auto = !text.trim().is_empty();
        if let Some(song) = self.song_by_key(key).cloned() {
            if auto {
                let _ = library::save_lyrics(&song, &text);
            } else {
                let _ = library::remove_lyrics(&song);
            }
        }
        let extra = self.state.extra_mut(key);
        extra.lyrics = Some(text.clone());
        extra.lyrics_source = LyricsSource::User;
        extra.lyrics_provider.clear();
        extra.lyrics_fetched_at = 0;
        extra.lyrics_autofetch = auto;
        if let Some(song) = self.songs.iter_mut().find(|s| s.key == key) {
            song.lyrics_override = Some(text.clone());
            song.lyrics_source = LyricsSource::User;
            song.lyrics_provider.clear();
            song.lyrics_autofetch = auto;
        }
        self.lyrics_status.remove(key);
        self.lyrics_search_hits.remove(key);
        self.lyrics_inflight.remove(key);
        self.lyrics_fetch_cache.remove(key);
        self.lyrics = None;
        self.lyrics_for = None;
        self.dirty = true;
        self.save_now();
        self.notify(self.t("Lyrics saved", "歌词已保存").to_owned());
    }

    pub fn save_fetched_lyrics(
        &mut self,
        key: &str,
        text: &str,
        source: LyricsSource,
        provider: &str,
        persist_now: bool,
    ) {
        let text = text.trim().to_owned();
        if text.is_empty() {
            return;
        }
        if let Some(song) = self.song_by_key(key).cloned() {
            let _ = library::save_lyrics(&song, &text);
        }
        let extra = self.state.extra_mut(key);
        extra.lyrics = Some(text.clone());
        extra.lyrics_source = source;
        extra.lyrics_provider = provider.to_owned();
        extra.lyrics_fetched_at = now_secs();
        extra.lyrics_autofetch = true;
        if let Some(song) = self.songs.iter_mut().find(|s| s.key == key) {
            song.lyrics_override = Some(text.clone());
            song.lyrics_source = source;
            song.lyrics_provider = provider.to_owned();
            song.lyrics_autofetch = true;
        }
        self.lyrics_fetch_cache.remove(key);
        self.lyrics_inflight.remove(key);
        self.lyrics_status.remove(key);
        if self.current_key.as_deref() == Some(key) {
            self.lyrics = Some(Arc::new(library::parse_lrc(&text)));
            self.lyrics_for = Some(key.to_owned());
        }
        self.dirty = true;
        if persist_now {
            self.save_now();
        }
    }

    pub fn lyrics_status_for(&self, key: &str) -> LyricsStatus {
        self.lyrics_status
            .get(key)
            .cloned()
            .unwrap_or(LyricsStatus::Idle)
    }

    pub fn lyrics_source_for(&self, key: &str) -> LyricsSource {
        self.state
            .songs
            .get(key)
            .map(|extra| extra.lyrics_source)
            .unwrap_or(LyricsSource::Local)
    }

    pub fn lyrics_provider_for(&self, key: &str) -> String {
        self.state
            .songs
            .get(key)
            .map(|extra| extra.lyrics_provider.clone())
            .unwrap_or_default()
    }

    fn set_lyrics_status(&mut self, key: &str, status: LyricsStatus) {
        if status == LyricsStatus::Idle {
            self.lyrics_status.remove(key);
        } else {
            self.lyrics_status.insert(key.to_owned(), status);
        }
    }

    fn cached_lyrics_status(&self, key: &str) -> Option<LyricsStatus> {
        let entry = self.lyrics_fetch_cache.fresh(key, now_secs())?;
        Some(match entry.status {
            lyrics_fetch::CachedStatus::NotFound => LyricsStatus::NotFound,
            lyrics_fetch::CachedStatus::Instrumental => LyricsStatus::Instrumental,
            lyrics_fetch::CachedStatus::Ambiguous => {
                LyricsStatus::Ambiguous(entry.candidates.min(lyrics_fetch::MAX_SEARCH_HITS))
            }
            lyrics_fetch::CachedStatus::Error => LyricsStatus::Error(
                entry
                    .error
                    .clone()
                    .unwrap_or_else(|| "fetch failed".to_owned()),
            ),
        })
    }

    fn start_lrclib_fetch(&mut self, song: &Song) {
        if self.lyrics_inflight.contains(&song.key) {
            return;
        }
        self.lyrics_inflight.insert(song.key.clone());
        self.set_lyrics_status(&song.key, LyricsStatus::Fetching);
        let providers = lyrics_fetch::provider_chain(&self.state.settings.lyrics_provider);
        self.lyrics_fetcher.send(FetchCommand::Lrclib {
            key: song.key.clone(),
            title: song.display_title().to_owned(),
            artist: song.display_artist().to_owned(),
            album: song.album.clone(),
            duration: song.duration,
            providers,
            simplified: self.state.settings.lyrics_simplified,
        });
    }

    fn maybe_auto_fetch_lyrics(&mut self, song: &Song) {
        if !self.state.settings.online_lyrics {
            return;
        }
        if !self
            .state
            .songs
            .get(&song.key)
            .map(|extra| extra.lyrics_autofetch)
            .unwrap_or(true)
        {
            self.set_lyrics_status(&song.key, LyricsStatus::Idle);
            return;
        }
        if let Some(status) = self.cached_lyrics_status(&song.key) {
            self.set_lyrics_status(&song.key, status);
            return;
        }
        self.start_lrclib_fetch(song);
    }

    pub fn retry_lyrics_for(&mut self, key: &str) {
        let Some(song) = self.song_by_key(key).cloned() else {
            return;
        };
        if !self.state.settings.online_lyrics {
            self.notify(
                self.t(
                    "Enable online lyrics in Settings",
                    "请先在设置中开启在线歌词",
                )
                .to_owned(),
            );
            return;
        }
        self.state.extra_mut(key).lyrics_autofetch = true;
        if let Some(song) = self.songs.iter_mut().find(|song| song.key == key) {
            song.lyrics_autofetch = true;
        }
        self.lyrics_fetch_cache.remove(key);
        self.lyrics_search_hits.remove(key);
        self.set_lyrics_status(key, LyricsStatus::Idle);
        self.start_lrclib_fetch(&song);
    }

    fn default_lyrics_keyword(song: &Song) -> String {
        let artist = song.display_artist().trim();
        if artist.is_empty() || artist.eq_ignore_ascii_case("unknown artist") {
            song.display_title().to_owned()
        } else {
            format!("{} {}", song.display_title(), artist)
        }
    }

    fn request_lyrics_search(&mut self, song: &Song, keyword: &str, seq: u64) {
        let providers = lyrics_fetch::provider_chain(&self.state.settings.lyrics_provider);
        self.lyrics_fetcher.send(FetchCommand::SearchHits {
            seq,
            key: song.key.clone(),
            keyword: keyword.to_owned(),
            title: song.display_title().to_owned(),
            artist: song.display_artist().to_owned(),
            duration: song.duration,
            providers,
            simplified: self.state.settings.lyrics_simplified,
        });
    }

    /// Opens the lyrics search dialog and starts a fresh keyword search.
    pub fn open_lyrics_search(&mut self, key: &str) {
        let Some(song) = self.song_by_key(key).cloned() else {
            return;
        };
        let keyword = Self::default_lyrics_keyword(&song);
        self.lyrics_search_seq += 1;
        let seq = self.lyrics_search_seq;
        self.modal = Some(Modal::LyricsSearch {
            key: key.to_owned(),
            keyword: keyword.clone(),
            hits: Vec::new(),
            statuses: Vec::new(),
            selected: 0,
            preview: String::new(),
            preview_for: None,
            preview_error: String::new(),
            loading: true,
            preview_loading: false,
            auto_preview: false,
            preview_tries: 0,
            seq,
        });
        self.request_lyrics_search(&song, &keyword, seq);
    }

    /// Reopens the dialog with the candidates already fetched for an automatic
    /// ambiguous result, without another network round trip.
    pub fn open_lyrics_search_cached(&mut self, key: &str) {
        let Some(song) = self.song_by_key(key).cloned() else {
            return;
        };
        let hits = self
            .lyrics_search_hits
            .get(key)
            .cloned()
            .unwrap_or_default();
        if hits.is_empty() {
            self.open_lyrics_search(key);
            return;
        }
        self.lyrics_search_seq += 1;
        let seq = self.lyrics_search_seq;
        let preview = hits
            .first()
            .and_then(|hit| hit.text.clone())
            .unwrap_or_default();
        self.modal = Some(Modal::LyricsSearch {
            key: key.to_owned(),
            keyword: Self::default_lyrics_keyword(&song),
            hits,
            statuses: Vec::new(),
            selected: 0,
            preview_for: if preview.is_empty() { None } else { Some(0) },
            preview,
            preview_error: String::new(),
            loading: false,
            preview_loading: false,
            auto_preview: false,
            preview_tries: 0,
            seq,
        });
    }

    /// Runs the search again with the keyword currently in the dialog.
    pub fn search_lyrics_again(&mut self, key: &str, keyword: &str) {
        let Some(song) = self.song_by_key(key).cloned() else {
            return;
        };
        self.lyrics_search_seq += 1;
        let seq = self.lyrics_search_seq;
        if let Some(Modal::LyricsSearch {
            keyword: field,
            hits,
            statuses,
            selected,
            preview,
            preview_for,
            preview_error,
            loading,
            preview_loading,
            auto_preview,
            preview_tries,
            seq: modal_seq,
            ..
        }) = self.modal.as_mut()
        {
            *field = keyword.to_owned();
            hits.clear();
            statuses.clear();
            *selected = 0;
            preview.clear();
            *preview_for = None;
            preview_error.clear();
            *loading = true;
            *preview_loading = false;
            *auto_preview = false;
            *preview_tries = 0;
            *modal_seq = seq;
        }
        self.request_lyrics_search(&song, keyword, seq);
    }

    /// Selects a search result and loads its text when the provider needs a
    /// second request.
    pub fn select_lyrics_hit(&mut self, key: &str, index: usize) {
        let (seq, hit) = {
            let Some(Modal::LyricsSearch {
                key: modal_key,
                hits,
                selected,
                preview,
                preview_for,
                preview_error,
                preview_loading,
                auto_preview,
                preview_tries,
                seq,
                ..
            }) = self.modal.as_mut()
            else {
                return;
            };
            if modal_key.as_str() != key {
                return;
            }
            let Some(hit) = hits.get(index).cloned() else {
                return;
            };
            *selected = index;
            *preview_for = Some(index);
            preview_error.clear();
            *preview_loading = false;
            *auto_preview = false;
            *preview_tries = 0;
            if let Some(text) = hit.text.clone() {
                *preview = text;
            } else {
                preview.clear();
                *preview_loading = true;
            }
            (*seq, hit)
        };
        if hit.text.is_none() {
            let simplified = self.state.settings.lyrics_simplified;
            self.lyrics_fetcher.send(FetchCommand::HitLyric {
                seq,
                key: key.to_owned(),
                hit,
                simplified,
            });
        }
    }

    /// Resets lyric appearance only; online, visibility and lock switches stay.
    pub fn reset_lyrics_appearance(&mut self) {
        let settings = &mut self.state.settings;
        settings.lyrics_font_size = 13.0;
        settings.lyrics_opacity = 100;
        settings.desktop_lyrics_font_size = 34.0;
        settings.desktop_lyrics_played_color = None;
        settings.desktop_lyrics_unplayed_color = None;
        self.mark_dirty();
        self.notify(
            self.t("Lyric appearance restored", "歌词外观已恢复默认")
                .to_owned(),
        );
    }

    pub fn clear_lyrics_fetch_cache(&mut self) {
        self.lyrics_fetch_cache.clear();
        self.lyrics_search_hits.clear();
        self.lyrics_status.clear();
        if let Some(key) = self.current_key.clone() {
            if self.lyrics.is_none() {
                if let Some(song) = self.song_by_key(&key).cloned() {
                    self.maybe_auto_fetch_lyrics(&song);
                }
            }
        }
        self.notify(
            self.t("Lyrics fetch cache cleared", "歌词获取缓存已清理")
                .to_owned(),
        );
    }

    fn candidate_to_hit(candidate: &LyricsCandidate) -> LyricsSearchHit {
        LyricsSearchHit {
            provider: candidate.record.provider().to_owned(),
            fetch_id: candidate.record.id.to_string(),
            track_name: candidate.record.track_name.clone(),
            artist_name: candidate.record.artist_name.clone(),
            album_name: candidate.record.album_name.clone(),
            duration: candidate.record.duration,
            instrumental: candidate.record.instrumental,
            synced: Some(candidate.record.is_synced()),
            text: candidate.record.text().map(str::to_owned),
        }
    }

    fn handle_lrclib_result(
        &mut self,
        key: &str,
        result: Result<Vec<lyrics_fetch::LrclibRecord>, String>,
    ) {
        self.lyrics_inflight.remove(key);
        let Some(song) = self.song_by_key(key).cloned() else {
            return;
        };
        match result {
            Ok(records) => {
                let ranked = lyrics_fetch::rank_candidates(
                    records,
                    song.display_title(),
                    song.display_artist(),
                    song.duration,
                );
                match lyrics_fetch::choose_match(ranked) {
                    lyrics_fetch::MatchOutcome::Best(candidate) => {
                        if let Some(text) = candidate.record.text() {
                            let text = text.to_owned();
                            let provider = candidate.record.provider().to_owned();
                            self.save_fetched_lyrics(
                                key,
                                &text,
                                LyricsSource::Lrclib,
                                &provider,
                                false,
                            );
                        } else {
                            self.lyrics_fetch_cache.record(
                                key,
                                lyrics_fetch::CachedStatus::NotFound,
                                0,
                                None,
                            );
                            self.set_lyrics_status(key, LyricsStatus::NotFound);
                        }
                    }
                    lyrics_fetch::MatchOutcome::Ambiguous(candidates) => {
                        let hits: Vec<LyricsSearchHit> =
                            candidates.iter().map(Self::candidate_to_hit).collect();
                        let count = hits.len();
                        self.lyrics_search_hits.insert(key.to_owned(), hits);
                        // Default to the best-ranked version so lyrics appear
                        // immediately; the search dialog remains available for
                        // switching to another version.
                        if let Some(text) = candidates.first().and_then(|item| item.record.text()) {
                            let text = text.to_owned();
                            let provider = candidates[0].record.provider().to_owned();
                            self.save_fetched_lyrics(
                                key,
                                &text,
                                LyricsSource::Lrclib,
                                &provider,
                                false,
                            );
                            let message = if self.lang() == Language::Zh {
                                format!(
                                    "已自动使用最匹配的版本（共 {count} 个），可在“歌词搜索”中切换。"
                                )
                            } else {
                                format!(
                                    "Using the closest version ({count} available). Use Lyrics search to switch."
                                )
                            };
                            self.notify(message);
                        } else {
                            self.lyrics_fetch_cache.record(
                                key,
                                lyrics_fetch::CachedStatus::Ambiguous,
                                count,
                                None,
                            );
                            self.set_lyrics_status(key, LyricsStatus::Ambiguous(count));
                        }
                    }
                    lyrics_fetch::MatchOutcome::Instrumental => {
                        self.lyrics_fetch_cache.record(
                            key,
                            lyrics_fetch::CachedStatus::Instrumental,
                            0,
                            None,
                        );
                        self.set_lyrics_status(key, LyricsStatus::Instrumental);
                    }
                    lyrics_fetch::MatchOutcome::None => {
                        self.lyrics_fetch_cache.record(
                            key,
                            lyrics_fetch::CachedStatus::NotFound,
                            0,
                            None,
                        );
                        self.set_lyrics_status(key, LyricsStatus::NotFound);
                    }
                }
            }
            Err(error) => {
                crate::console::log(format!("online lyrics lookup failed for {key}: {error}"));
                self.lyrics_fetch_cache.record(
                    key,
                    lyrics_fetch::CachedStatus::Error,
                    0,
                    Some(error.clone()),
                );
                self.set_lyrics_status(key, LyricsStatus::Error(error));
            }
        }
    }

    fn handle_search_hits(
        &mut self,
        seq: u64,
        key: &str,
        hits: Vec<LyricsSearchHit>,
        statuses: Vec<ProviderStatus>,
    ) {
        if seq != self.lyrics_search_seq {
            return;
        }
        self.lyrics_search_hits.insert(key.to_owned(), hits.clone());
        let mut preview_hit = None;
        if let Some(Modal::LyricsSearch {
            key: modal_key,
            hits: modal_hits,
            statuses: modal_statuses,
            selected,
            preview,
            preview_for,
            preview_error,
            loading,
            preview_loading,
            auto_preview,
            preview_tries,
            seq: modal_seq,
            ..
        }) = self.modal.as_mut()
        {
            if modal_key.as_str() == key && *modal_seq == seq {
                *modal_hits = hits;
                *modal_statuses = statuses;
                *loading = false;
                *selected = 0;
                preview_error.clear();
                *preview_loading = false;
                *preview_for = None;
                *auto_preview = true;
                *preview_tries = 0;
                preview.clear();
                if let Some(hit) = modal_hits.first().cloned() {
                    *preview_for = Some(0);
                    if let Some(text) = hit.text.clone() {
                        *preview = text;
                        *auto_preview = false;
                    } else {
                        *preview_loading = true;
                        preview_hit = Some(hit);
                    }
                }
            }
        }
        if let Some(hit) = preview_hit {
            let simplified = self.state.settings.lyrics_simplified;
            self.lyrics_fetcher.send(FetchCommand::HitLyric {
                seq,
                key: key.to_owned(),
                hit,
                simplified,
            });
        }
    }

    fn handle_hit_lyric(
        &mut self,
        seq: u64,
        key: &str,
        fetch_id: &str,
        provider: &str,
        result: Result<Option<String>, String>,
    ) {
        if seq != self.lyrics_search_seq {
            return;
        }
        let empty_message = self
            .t("This version has no lyrics.", "这个版本没有歌词。")
            .to_owned();
        let mut next_hit = None;
        {
            let Some(Modal::LyricsSearch {
                key: modal_key,
                hits,
                selected,
                preview,
                preview_for,
                preview_error,
                preview_loading,
                auto_preview,
                preview_tries,
                ..
            }) = self.modal.as_mut()
            else {
                return;
            };
            if modal_key.as_str() != key || *preview_for != Some(*selected) {
                return;
            }
            let Some(hit) = hits.get(*selected) else {
                return;
            };
            if hit.fetch_id != fetch_id || hit.provider != provider {
                return;
            }
            *preview_loading = false;
            let can_advance = *auto_preview && *preview_tries < 3 && *selected + 1 < hits.len();
            match result {
                Ok(Some(text)) => {
                    *preview = text;
                    preview_error.clear();
                    *auto_preview = false;
                }
                Ok(None) => {
                    if can_advance {
                        *preview_tries += 1;
                        *selected += 1;
                        *preview_for = Some(*selected);
                        preview.clear();
                        preview_error.clear();
                        *preview_loading = true;
                        next_hit = hits.get(*selected).cloned();
                    } else {
                        preview.clear();
                        *preview_error = empty_message;
                        *auto_preview = false;
                    }
                }
                Err(error) => {
                    if can_advance {
                        *preview_tries += 1;
                        *selected += 1;
                        *preview_for = Some(*selected);
                        preview.clear();
                        preview_error.clear();
                        *preview_loading = true;
                        next_hit = hits.get(*selected).cloned();
                    } else {
                        preview.clear();
                        *preview_error = error;
                        *auto_preview = false;
                    }
                }
            }
        }
        if let Some(hit) = next_hit {
            let simplified = self.state.settings.lyrics_simplified;
            self.lyrics_fetcher.send(FetchCommand::HitLyric {
                seq,
                key: key.to_owned(),
                hit,
                simplified,
            });
        }
    }

    fn handle_fetch_event(&mut self, event: FetchEvent) {
        match event {
            FetchEvent::Lrclib { key, result } => {
                self.handle_lrclib_result(&key, result);
            }
            FetchEvent::SearchHits {
                seq,
                key,
                hits,
                statuses,
            } => {
                self.handle_search_hits(seq, &key, hits, statuses);
            }
            FetchEvent::HitLyric {
                seq,
                key,
                fetch_id,
                provider,
                result,
            } => {
                self.handle_hit_lyric(seq, &key, &fetch_id, &provider, result);
            }
            FetchEvent::Skipped { key } => {
                self.lyrics_inflight.remove(&key);
                if self.lyrics_status_for(&key) == LyricsStatus::Fetching {
                    self.set_lyrics_status(&key, LyricsStatus::Idle);
                }
            }
        }
    }

    fn poll_lyrics_fetch(&mut self) {
        let mut events = Vec::new();
        while let Some(event) = self.lyrics_fetcher.try_recv() {
            events.push(event);
        }
        for event in events {
            self.handle_fetch_event(event);
        }
    }

    pub fn set_bookmark(&mut self, key: &str, note: String) {
        if self.is_remote_key(key) {
            self.notify(
                self.t(
                    "Songs in the phone library are read-only",
                    "手机曲库为只读，不能在电脑端添加书签",
                )
                .to_owned(),
            );
            return;
        }
        let position = if self.current_key.as_deref() == Some(key) {
            self.position()
        } else {
            0.0
        };
        let extra = self.state.extra_mut(key);
        extra.bookmarks.push(Bookmark {
            position,
            note,
            created: now_secs(),
        });
        self.dirty = true;
        self.save_now();
        self.notify(self.t("Bookmark added", "书签已添加").to_owned());
    }

    pub fn jump_to_bookmark(&mut self, key: &str, position: f64) {
        if let Some(queue) = self.active_queue() {
            if let Some(index) = queue.songs.iter().position(|k| k == key) {
                self.forced_next_remaining = 0;
                self.start_index(index, position);
                return;
            }
        }
        if let Some(key_index) = self.songs.iter().position(|s| s.key == key) {
            let keys: Vec<String> = self.songs.iter().map(|s| s.key.clone()).collect();
            let name = self.t("Bookmarks", "书签").to_owned();
            self.play_context(keys, key_index, &name);
            self.seek_to(position);
        }
    }

    pub fn toggle_selected(&mut self, key: &str) {
        if !self.selected.remove(key) {
            self.selected.insert(key.to_owned());
        }
    }

    pub fn select_all(&mut self, keys: Vec<String>) {
        if self.selected.len() == keys.len() && keys.iter().all(|k| self.selected.contains(k)) {
            self.selected.clear();
        } else {
            self.selected = keys.into_iter().collect();
        }
    }

    pub fn selection_or_current(&self) -> Vec<String> {
        if !self.selected.is_empty() {
            self.selected.iter().cloned().collect()
        } else {
            self.current_key.iter().cloned().collect()
        }
    }

    pub fn open_tag_editor(&mut self) {
        let keys = self.selection_or_current();
        if keys.is_empty() {
            return;
        }
        if keys.iter().any(|key| self.is_remote_key(key)) {
            self.notify(
                self.t(
                    "Songs in the phone library are read-only",
                    "手机曲库为只读，不能在电脑端编辑标签",
                )
                .to_owned(),
            );
            return;
        }
        let first = self.song_by_key(&keys[0]);
        let (title, artist, album, genre, year, track, cover) = if let Some(song) = first {
            (
                if keys.len() == 1 {
                    song.title.clone()
                } else {
                    String::new()
                },
                if keys.len() == 1 {
                    song.artist.clone()
                } else {
                    String::new()
                },
                if keys.len() == 1 {
                    song.album.clone()
                } else {
                    String::new()
                },
                if keys.len() == 1 {
                    song.genre.clone()
                } else {
                    String::new()
                },
                if keys.len() == 1 {
                    song.year.clone()
                } else {
                    String::new()
                },
                if keys.len() == 1 && song.track > 0 {
                    song.track.to_string()
                } else {
                    String::new()
                },
                song.cover_path
                    .as_ref()
                    .map(|p| p.to_string_lossy().to_string()),
            )
        } else {
            (
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                None,
            )
        };
        self.modal = Some(Modal::TagEditor(TagEditorState {
            keys,
            title,
            artist,
            album,
            genre,
            year,
            track,
            cover,
        }));
    }

    pub fn open_lyrics_editor(&mut self) {
        let Some(song) = self.current_song().cloned() else {
            return;
        };
        let text = self
            .lyrics
            .clone()
            .map(|lines| {
                lines
                    .iter()
                    .map(|(time, text)| {
                        let minutes = (*time / 60.0).floor() as u32;
                        let seconds = *time % 60.0;
                        format!("[{:02}:{:05.2}]{}\n", minutes, seconds, text)
                    })
                    .collect::<String>()
            })
            .or_else(|| library::load_lyrics(&song))
            .unwrap_or_default();
        self.modal = Some(Modal::LyricsEditor {
            key: song.key.clone(),
            text,
        });
    }

    pub fn add_library_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            let canonical = canonical_clean(&folder);
            let text = canonical.to_string_lossy().to_string();
            if !self.state.library_roots.iter().any(|r| r == &text) {
                self.state.library_roots.push(text);
                self.dirty = true;
                self.save_now();
                self.start_scan();
            }
        }
    }

    pub fn add_excluded_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            let canonical = canonical_clean(&folder);
            let text = canonical.to_string_lossy().to_string();
            if !self.state.excluded.iter().any(|r| r == &text) {
                self.state.excluded.push(text);
                self.dirty = true;
                self.save_now();
                self.start_scan();
            }
        }
    }

    pub fn add_included_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            let canonical = canonical_clean(&folder);
            let text = canonical.to_string_lossy().to_string();
            if !self.state.included.iter().any(|r| r == &text) {
                self.state.included.push(text);
                self.dirty = true;
                self.save_now();
                self.start_scan();
            }
        }
    }

    pub fn export_queue_m3u(&mut self, id: u64) {
        let Some(queue) = self.state.queue_by_id(id) else {
            return;
        };
        let default_name = format!("{}.m3u", sanitize_file(&queue.name));
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("M3U playlist", &["m3u", "m3u8"])
            .save_file()
        else {
            return;
        };
        let songs: Vec<Song> = queue
            .songs
            .iter()
            .filter_map(|key| self.song_by_key(key).cloned())
            .collect();
        match library::export_m3u(&path, &songs) {
            Ok(()) => self.notify(self.t("Playlist exported", "已导出").to_owned()),
            Err(error) => self.notify(format!("Export failed: {error}")),
        }
    }

    pub fn export_playlist_m3u(&mut self, id: u64) {
        let Some(playlist) = self.state.playlist_by_id(id) else {
            return;
        };
        let default_name = format!("{}.m3u", sanitize_file(&playlist.name));
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(&default_name)
            .add_filter("M3U playlist", &["m3u", "m3u8"])
            .save_file()
        else {
            return;
        };
        let songs: Vec<Song> = playlist
            .songs
            .iter()
            .filter_map(|key| self.song_by_key(key).cloned())
            .collect();
        match library::export_m3u(&path, &songs) {
            Ok(()) => self.notify(self.t("Playlist exported", "已导出").to_owned()),
            Err(error) => self.notify(format!("Export failed: {error}")),
        }
    }

    pub fn import_m3u(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("M3U playlist", &["m3u", "m3u8"])
            .pick_file()
        else {
            return;
        };
        let paths = library::parse_m3u(&path);
        let matched: Vec<String> = paths
            .iter()
            .filter_map(|path| {
                let key = normalize_key(&canonical_clean(path));
                self.songs
                    .iter()
                    .find(|s| s.key == key)
                    .map(|s| s.key.clone())
            })
            .collect();
        if matched.is_empty() {
            self.notify(
                self.t(
                    "No songs from this playlist were found in the library",
                    "歌单中的歌曲均不在曲库中",
                )
                .to_owned(),
            );
            return;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Imported playlist")
            .to_owned();
        self.create_playlist(name, matched);
        self.notify(self.t("Playlist imported", "歌单已导入").to_owned());
    }

    pub fn export_most_played_csv(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("most-played.csv")
            .add_filter("CSV", &["csv"])
            .save_file()
        else {
            return;
        };
        let mut songs: Vec<Song> = self.songs.clone();
        songs.sort_by(|a, b| b.play_count.cmp(&a.play_count));
        match library::export_csv(&path, &songs) {
            Ok(()) => self.notify(self.t("CSV exported", "CSV 已导出").to_owned()),
            Err(error) => self.notify(format!("Export failed: {error}")),
        }
    }

    pub fn export_backup(&mut self) {
        self.save_now();
        let backup = backup::make_backup(&self.state);
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("lilt-backup.json")
            .add_filter("Lilt backup", &["json"])
            .save_file()
        else {
            return;
        };
        let path = if path.extension().is_none() {
            path.with_extension("json")
        } else {
            path
        };
        let result = backup::to_json(&backup).and_then(|text| {
            std::fs::write(&path, text)
                .map_err(|error| format!("Could not write the backup: {error}"))
        });
        match result {
            Ok(()) => {
                let name = path
                    .file_name()
                    .map(|value| value.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.display().to_string());
                self.notify(format!(
                    "{} {name}",
                    self.t("Backup saved:", "备份已保存：")
                ));
            }
            Err(error) => self.notify(error),
        }
    }

    pub fn choose_backup_to_restore(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Lilt backup", &["json"])
            .pick_file()
        else {
            return;
        };
        let backup = match backup::read_file(&path) {
            Ok(backup) => backup,
            Err(error) => {
                self.notify(error);
                return;
            }
        };
        let name = path
            .file_name()
            .map(|value| value.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());
        let body = format!(
            "{} {name}\n\n{}\n\n{}",
            self.t("File:", "文件："),
            backup::describe(&backup.data),
            self.t(
                "This replaces the playlists, queues, favourites, lyrics, bookmarks and settings currently on this device. The music files themselves are not changed.",
                "这会替换本机现有的歌单、队列、收藏、歌词、书签与设置；音频文件本身不会被修改。",
            ),
        );
        self.modal = Some(Modal::Confirm {
            title: self.t("Restore this backup?", "恢复此备份？").to_owned(),
            body,
            action: ConfirmAction::RestoreBackup(path.to_string_lossy().to_string()),
        });
    }

    pub fn restore_backup(&mut self, path: &str) {
        let backup = match backup::read_file(Path::new(path)) {
            Ok(backup) => backup,
            Err(error) => {
                self.notify(error);
                return;
            }
        };
        // A scan started with the old state cannot be reused. Drop its
        // receiver; the worker only sends progress and exits on its own.
        self.scan_rx = None;
        self.scanning = false;
        self.scan_silent = false;
        self.scan_trigger = None;
        self.pending_scan = None;
        if let Some(audio) = &mut self.audio {
            audio.stop();
        }
        self.playing = false;
        self.fade = None;
        self.current_key = None;
        self.pending_next = None;
        self.forced_next_remaining = 0;
        self.lyrics = None;
        self.lyrics_for = None;
        self.selected.clear();
        self.detail = None;
        self.modal = None;
        let current_roots = self.state.library_roots.clone();
        let summary = backup::apply_backup(&mut self.state, backup, &current_roots);
        self.shuffle = self.state.settings.shuffle;
        self.repeat = self.state.settings.repeat;
        self.reset_shuffle_cycle();
        let mut eq = self.state.eq_profile(self.state.settings.eq_device);
        eq.enabled = self.state.settings.eq_enabled;
        self.active_eq = eq.clone();
        if let Ok(mut guard) = self.eq_shared.write() {
            *guard = eq;
        }
        if let Some(audio) = &mut self.audio {
            audio.set_volume(self.state.settings.volume);
            audio.set_speed(self.state.settings.playback_speed);
        }
        crate::console::set_enabled(self.state.settings.developer_mode);
        self.dirty = true;
        self.start_scan();
        self.save_now();
        self.notify(format!(
            "{} {} {}, {} {}",
            self.t("Backup restored:", "备份已恢复："),
            summary.playlists,
            self.t("playlists", "个歌单"),
            summary.queues,
            self.t("queues", "个队列"),
        ));
    }

    pub fn missing_file_count(&self) -> usize {
        let available: HashSet<&str> = self.songs.iter().map(|s| s.key.as_str()).collect();
        let mut keys: HashSet<&str> = HashSet::new();
        for playlist in &self.state.playlists {
            for key in &playlist.songs {
                if !available.contains(key.as_str()) {
                    keys.insert(key);
                }
            }
        }
        for queue in &self.state.queues {
            for key in &queue.songs {
                if !available.contains(key.as_str()) {
                    keys.insert(key);
                }
            }
        }
        for (key, extra) in &self.state.songs {
            let has_user_data = extra.favorite
                || extra.play_count > 0
                || extra.lyrics.is_some()
                || !extra.bookmarks.is_empty();
            if has_user_data && !available.contains(key.as_str()) {
                keys.insert(key);
            }
        }
        keys.len()
    }

    pub fn open_missing_files(&mut self) {
        let files = self.missing_files();
        self.modal = Some(Modal::MissingFiles(files));
    }

    pub fn open_quark_link_modal(&mut self, initial_input: &str) {
        use crate::quark_link::{parse_quark_input, QuarkInputParse};
        let (result, error) = if initial_input.trim().is_empty() {
            (None, String::new())
        } else {
            match parse_quark_input(initial_input) {
                QuarkInputParse::Found(info) => (Some(info), String::new()),
                QuarkInputParse::DetailPageOnly => (
                    None,
                    self.t(
                        "This is a song page URL. On that page right-click “下载歌曲” and copy its link (containing /dp/), then paste it here.",
                        "这是歌曲详情页地址。请在该页右键「下载歌曲」按钮复制链接（含 /dp/ 的地址）后粘贴到这里。",
                    )
                    .to_owned(),
                ),
                QuarkInputParse::Unrecognized => (
                    None,
                    self.t(
                        "No Quark share link found in the pasted text.",
                        "未能从粘贴内容中识别出夸克网盘链接。",
                    )
                    .to_owned(),
                ),
            }
        };
        self.modal = Some(Modal::QuarkLink {
            keyword: self.search.trim().to_owned(),
            input: initial_input.to_owned(),
            result,
            error,
            copied_at: None,
        });
    }

    /// Groups files that share normalised tags and a similar length. The best
    /// copy sorts first inside each group.
    pub fn open_duplicates(&mut self) {
        let candidates: Vec<duplicates::DuplicateCandidate> = self
            .songs
            .iter()
            .map(|song| duplicates::DuplicateCandidate {
                title: song.display_title().to_owned(),
                artist: song.artist.clone(),
                duration: song.duration,
                size: song.size,
                bitrate: song.bitrate,
            })
            .collect();
        let groups = duplicates::find_duplicate_groups(&candidates);
        let views = groups
            .into_iter()
            .map(|group| {
                group
                    .songs
                    .into_iter()
                    .filter_map(|index| self.songs.get(index).cloned())
                    .collect()
            })
            .filter(|group: &Vec<Song>| group.len() >= 2)
            .collect();
        self.modal = Some(Modal::Duplicates(views));
    }

    /// Playlist, queue and user-data references that no longer resolve to a
    /// file on disk. Playlists keep their keys across rescans on purpose so a
    /// moved file can be pointed at its new path.
    pub fn missing_files(&self) -> Vec<MissingFile> {
        let available: HashSet<String> = self
            .songs
            .iter()
            .filter(|song| song.exists())
            .map(|song| song.key.clone())
            .collect();
        let mut entries: HashMap<String, MissingFile> = HashMap::new();
        for playlist in &self.state.playlists {
            for key in &playlist.songs {
                if available.contains(key) {
                    continue;
                }
                let entry = entries
                    .entry(key.clone())
                    .or_insert_with(|| missing_file_entry(&self.state, key));
                if !entry.playlists.contains(&playlist.name) {
                    entry.playlists.push(playlist.name.clone());
                }
            }
        }
        for queue in &self.state.queues {
            for key in &queue.songs {
                if available.contains(key) {
                    continue;
                }
                let entry = entries
                    .entry(key.clone())
                    .or_insert_with(|| missing_file_entry(&self.state, key));
                if !entry.queues.contains(&queue.name) {
                    entry.queues.push(queue.name.clone());
                }
            }
        }
        for song in &self.songs {
            if song.exists() {
                continue;
            }
            entries.entry(song.key.clone()).or_insert_with(|| {
                let mut entry = missing_file_entry(&self.state, &song.key);
                entry.title = song.display_title().to_owned();
                entry.path = song.path.to_string_lossy().to_string();
                entry
            });
        }
        for (key, extra) in &self.state.songs {
            if available.contains(key) {
                continue;
            }
            let has_user_data = extra.favorite
                || extra.play_count > 0
                || extra.lyrics.is_some()
                || !extra.bookmarks.is_empty();
            if has_user_data {
                entries
                    .entry(key.clone())
                    .or_insert_with(|| missing_file_entry(&self.state, key));
            }
        }
        let mut out: Vec<MissingFile> = entries.into_values().collect();
        out.sort_by(|a, b| pinyin_sort_key(&a.title).cmp(&pinyin_sort_key(&b.title)));
        out
    }

    pub fn relink_missing_file(&mut self, old_key: &str) {
        let file_name = Path::new(old_key)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("audio");
        let mut dialog = rfd::FileDialog::new()
            .add_filter("Audio", crate::library::AUDIO_EXTENSIONS)
            .set_file_name(file_name);
        if let Some(parent) = Path::new(old_key).parent() {
            if parent.is_dir() {
                dialog = dialog.set_directory(parent);
            }
        }
        let Some(path) = dialog.pick_file() else {
            return;
        };
        match self.relink_missing_file_to(old_key, &path) {
            Ok(()) => self.notify(self.t("File re-linked", "文件已重新关联").to_owned()),
            Err(error) => self.notify(error),
        }
    }

    /// Replaces every reference to `old_key` with the chosen local audio file.
    /// The file must be inside one of the configured library roots so the next
    /// scan keeps it in the library.
    pub fn relink_missing_file_to(&mut self, old_key: &str, path: &Path) -> Result<(), String> {
        if !library::is_audio(path) {
            return Err(self
                .t(
                    "Choose an audio file Lilt can scan.",
                    "请选择 Lilt 可以扫描的音频文件。",
                )
                .to_owned());
        }
        let canonical = canonical_clean(path);
        if !canonical.is_file() {
            return Err(self
                .t("That file no longer exists.", "该文件已不存在。")
                .to_owned());
        }
        let roots: Vec<PathBuf> = self
            .state
            .library_roots
            .iter()
            .map(|root| canonical_clean(Path::new(root)))
            .collect();
        if !roots.is_empty() && !roots.iter().any(|root| path_under(&canonical, root)) {
            return Err(self
                .t(
                    "Choose a file inside one of the library folders.",
                    "请选择曲库文件夹内的文件。",
                )
                .to_owned());
        }
        let new_key = normalize_key(&canonical);
        let mut extras = self.state.songs.clone();
        if let Some(extra) = extras.remove(old_key) {
            extras.entry(new_key.clone()).or_insert(extra);
        }
        let Some(song) = library::read_song(&canonical, &extras) else {
            return Err(self
                .t(
                    "That file could not be read as audio.",
                    "无法将该文件读取为音频。",
                )
                .to_owned());
        };
        apply_relink(
            &mut self.state,
            &mut self.songs,
            &mut self.current_key,
            &mut self.selected,
            old_key,
            song,
        );
        self.rebuild_groups();
        self.folders = FolderIndex::build(&self.songs, &roots);
        self.dirty = true;
        self.save_now();
        Ok(())
    }

    pub fn folder_song_keys(&self, path: &Path) -> Vec<String> {
        self.songs
            .iter()
            .filter(|s| path_under(&s.path, path))
            .map(|s| s.key.clone())
            .collect()
    }

    pub fn filtered_indices(&self) -> Vec<usize> {
        filter_and_sort(
            &self.songs,
            &self.search,
            self.sort,
            self.sort_desc,
            None,
            None,
        )
    }

    /// Records a completed search, newest first, keeping the same twelve-entry
    /// cap and case-insensitive dedupe as Android's search history.
    pub fn record_search(&mut self, query: &str) {
        if record_recent_search(&mut self.state, query) {
            self.dirty = true;
        }
    }

    pub fn clear_search_history(&mut self) {
        if !self.state.recent_searches.is_empty() {
            self.state.recent_searches.clear();
            self.dirty = true;
        }
    }

    pub fn search_results(&mut self) -> SearchResults {
        let query = self.search.trim().to_lowercase();
        let playlist_names: Vec<_> = self
            .state
            .playlists
            .iter()
            .map(|p| (p.id, p.name.clone()))
            .collect();
        if let Some((cached_query, names, results)) = &self.search_cache {
            if cached_query == &query && names == &playlist_names {
                return results.clone();
            }
        }

        let mut songs = Vec::new();
        let mut albums = Vec::new();
        let mut artists = Vec::new();
        let mut folders = Vec::new();
        let mut playlists = Vec::new();
        if query.is_empty() {
            return SearchResults::default();
        }
        let best_rank = |values: &[&str]| {
            values
                .iter()
                .filter_map(|value| pinyin_search_rank(value, &query))
                .min()
        };
        let mut song_ranks = HashMap::new();
        for (index, song) in self.songs.iter().enumerate() {
            let filename = song.path.file_name().map(|name| name.to_string_lossy());
            let rank = best_rank(&[
                song.display_title(),
                song.display_artist(),
                song.display_album(),
                &song.genre,
                &song.path.to_string_lossy(),
            ])
            .into_iter()
            .chain(
                filename
                    .as_deref()
                    .and_then(|name| pinyin_search_rank(name, &query)),
            )
            .min();
            if let Some(rank) = rank {
                songs.push(index);
                song_ranks.insert(index, rank);
            }
        }
        for (index, album) in self.albums.iter().enumerate() {
            if best_rank(&[&album.name, &album.artist]).is_some() {
                albums.push(index);
            }
        }
        for (index, artist) in self.artists.iter().enumerate() {
            if pinyin_search_rank(&artist.name, &query).is_some() {
                artists.push(index);
            }
        }
        for info in self.folders.folders.values() {
            if best_rank(&[&info.name, &info.path.to_string_lossy()]).is_some() {
                folders.push(info.path.clone());
            }
        }
        for playlist in &self.state.playlists {
            if pinyin_search_rank(&playlist.name, &query).is_some() {
                playlists.push(playlist.id);
            }
        }
        songs.sort_by(|a, b| {
            song_ranks[a].cmp(&song_ranks[b]).then(
                pinyin_sort_key(self.songs[*a].display_title())
                    .cmp(&pinyin_sort_key(self.songs[*b].display_title())),
            )
        });
        albums.sort_by_cached_key(|index| {
            (
                best_rank(&[&self.albums[*index].name, &self.albums[*index].artist]),
                pinyin_sort_key(&self.albums[*index].name),
            )
        });
        artists.sort_by_cached_key(|index| {
            (
                pinyin_search_rank(&self.artists[*index].name, &query),
                pinyin_sort_key(&self.artists[*index].name),
            )
        });
        folders.sort_by_key(|p| p.file_name().map(|n| pinyin_sort_key(&n.to_string_lossy())));
        let results = SearchResults {
            songs,
            albums,
            artists,
            folders,
            playlists,
        };
        self.search_cache = Some((query, playlist_names, results.clone()));
        results
    }

    pub fn navigate(&mut self, page: Page) {
        self.page = page;
        self.detail = None;
        self.folder_path = None;
        self.selected.clear();
        self.search.clear();
        self.now_playing = false;
        self.queue_drawer = false;
        self.queue_scroll_to_current = false;
        self.scroll_to_current = false;
    }

    /// Toggles the queue drawer. Opening always asks the list to reveal the
    /// current track; closing leaves the scroll position alone.
    pub fn toggle_queue_drawer(&mut self) {
        self.queue_drawer = !self.queue_drawer;
        if self.queue_drawer {
            self.queue_scroll_to_current = true;
        }
    }

    /// Opens the complete song list and asks the table to scroll the playing
    /// row into view. The flag is consumed by `common::song_table_list` so
    /// later refreshes do not move the list again.
    pub fn locate_current_song(&mut self) {
        if self.current_song().is_none() {
            self.notify(self.t("Nothing is playing", "暂无播放歌曲").to_owned());
            return;
        }
        self.navigate(Page::Songs);
        self.selection_mode = false;
        self.jump_letter = None;
        self.scroll_to_current = true;
    }

    pub fn open_album(&mut self, name: String) {
        self.detail = Some(DetailPage::Album(name));
        self.search.clear();
    }

    pub fn open_artist(&mut self, name: String) {
        self.detail = Some(DetailPage::Artist(name));
        self.search.clear();
    }

    pub fn open_playlist(&mut self, id: u64) {
        self.detail = Some(DetailPage::Playlist(id));
        self.search.clear();
    }

    pub fn open_queue(&mut self, id: u64) {
        self.detail = Some(DetailPage::Queue(id));
        self.search.clear();
    }

    pub fn open_folder(&mut self, path: PathBuf) {
        self.page = Page::Folders;
        self.detail = None;
        self.folder_path = Some(path);
        self.selected.clear();
        self.search.clear();
    }

    pub fn go_back(&mut self) {
        if self.detail.is_some() {
            self.detail = None;
        } else if self.folder_path.is_some() {
            let parent = self
                .folder_path
                .as_ref()
                .and_then(|p| p.parent())
                .map(|p| p.to_path_buf());
            if let Some(parent) = parent {
                if self
                    .state
                    .library_roots
                    .iter()
                    .any(|root| Path::new(root) == &parent)
                {
                    self.folder_path = Some(parent);
                } else {
                    self.folder_path = None;
                }
            } else {
                self.folder_path = None;
            }
        }
    }

    pub fn breadcrumb(&self) -> Vec<(String, Option<PathBuf>)> {
        let mut chain = vec![(self.t("Library", "曲库").to_owned(), None)];
        let Some(path) = &self.folder_path else {
            return chain;
        };
        if let Some(root) = self
            .state
            .library_roots
            .iter()
            .map(|r| canonical_clean(&PathBuf::from(r)))
            .find(|r| path_under(path, r))
        {
            chain.push((
                root.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "Library".to_owned()),
                Some(root.clone()),
            ));
            let mut current = root.clone();
            if let Ok(rest) = path.strip_prefix(&root) {
                for component in rest.components() {
                    current.push(component);
                    chain.push((
                        component.as_os_str().to_string_lossy().to_string(),
                        Some(current.clone()),
                    ));
                }
            }
            if let Some(last) = chain.last_mut() {
                last.1 = None;
            }
        }
        chain
    }

    pub fn load_cover_texture(
        &mut self,
        ctx: &egui::Context,
        song: &Song,
    ) -> Option<egui::TextureHandle> {
        let key = cover_key(song);
        if let Some(cached) = self.cover_cache.get(&key) {
            return cached.clone();
        }
        let bytes = if self.is_remote_key(&song.key) {
            self.lan_cover_bytes(&song)
        } else if let Some(path) = &song.cover_path {
            std::fs::read(path).ok()
        } else {
            library::read_cover(&song.path)
        };
        let mut extracted_palette = None;
        let texture = bytes.and_then(|bytes| {
            let image = image::load_from_memory(&bytes).ok()?.to_rgba8();
            let size = [image.width() as usize, image.height() as usize];
            extracted_palette =
                theme::cover_palette_from_image(image.as_raw(), self.palette.accent);
            let pixels = image.into_raw();
            let color = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
            Some(ctx.load_texture(&key, color, egui::TextureOptions::LINEAR))
        });
        if let Some(palette) = extracted_palette {
            self.cover_palette_cache.insert(key.clone(), palette);
        }
        self.cover_cache.insert(key, texture.clone());
        texture
    }

    /// The now-playing surface uses the actual cover, falling back to the
    /// deterministic generated cover only when the file has no embedded art.
    pub fn cover_palette_for(&mut self, ctx: &egui::Context, song: &Song) -> CoverPalette {
        let key = cover_key(song);
        if let Some(palette) = self.cover_palette_cache.get(&key) {
            return *palette;
        }
        self.load_cover_texture(ctx, song);
        self.cover_palette_cache
            .get(&key)
            .copied()
            .unwrap_or_else(|| theme::cover_palette(&song.album, self.palette.accent, true))
    }

    pub fn clear_cover_cache(&mut self) {
        self.cover_cache.clear();
        self.cover_palette_cache.clear();
        self.now_playing_media_key = None;
        self.now_playing_cover = None;
    }

    /// Prepare the cover texture and palette for the current track once, so the
    /// now-playing page can borrow the Song and lyrics instead of cloning them
    /// on every frame.
    pub fn prepare_now_playing_media(
        &mut self,
        ctx: &egui::Context,
    ) -> (Option<egui::TextureHandle>, CoverPalette) {
        let key = (
            self.current_key.clone(),
            self.song_display_rev,
            self.theme_key,
        );
        if self.now_playing_media_key.as_ref() == Some(&key) {
            return (self.now_playing_cover.clone(), self.now_playing_palette);
        }
        let song = self
            .current_key
            .clone()
            .and_then(|key| self.song_by_key(&key).cloned());
        let cover = song
            .as_ref()
            .and_then(|song| self.load_cover_texture(ctx, song));
        let palette = song
            .as_ref()
            .map(|song| self.cover_palette_for(ctx, song))
            .unwrap_or_else(|| theme::cover_palette("Lilt", self.palette.accent, true));
        self.now_playing_media_key = Some(key);
        self.now_playing_cover = cover.clone();
        self.now_playing_palette = palette;
        (cover, palette)
    }

    fn media_info(&self) -> MediaInfo {
        let song = self.current_song();
        let duration = song.map(|song| song.duration).unwrap_or(0.0);
        MediaInfo {
            title: song
                .map(|song| song.display_title().to_owned())
                .unwrap_or_default(),
            artist: song
                .map(|song| song.display_artist().to_owned())
                .unwrap_or_default(),
            album: song
                .map(|song| song.display_album().to_owned())
                .unwrap_or_default(),
            playing: self.playing,
            position: self.position().min(duration),
            duration,
            shuffle: self.shuffle,
            repeat: self.repeat,
        }
    }

    fn companion_snapshot(&mut self, ctx: &egui::Context) -> CompanionSnapshot {
        let current = self.current_song().cloned();
        let cover = current
            .as_ref()
            .and_then(|song| self.load_cover_texture(ctx, song));
        let lyrics_key = current.as_ref().map(|song| song.key.clone());
        let lyrics_offset_ms = lyrics_key
            .as_deref()
            .map(|key| self.lyrics_offset_for(key))
            .unwrap_or(0);
        // Only the desktop-lyrics viewport reads the lines; the Arc keeps the
        // snapshot cheap even when both windows are open.
        let lyrics = if self.state.settings.desktop_lyrics {
            self.lyrics.clone().unwrap_or_default()
        } else {
            Arc::new(Vec::new())
        };
        let duration = current.as_ref().map(|song| song.duration).unwrap_or(0.0);
        let played_color = self
            .state
            .settings
            .desktop_lyrics_played_color
            .map(|[r, g, b]| egui::Color32::from_rgb(r, g, b))
            .unwrap_or_else(|| {
                let [r, g, b] = crate::model::DEFAULT_DESKTOP_LYRIC_PLAYED_COLOR;
                egui::Color32::from_rgb(r, g, b)
            });
        let unplayed_color = self
            .state
            .settings
            .desktop_lyrics_unplayed_color
            .map(|[r, g, b]| egui::Color32::from_rgb(r, g, b))
            .unwrap_or_else(|| {
                let [r, g, b] = crate::model::DEFAULT_DESKTOP_LYRIC_UNPLAYED_COLOR;
                egui::Color32::from_rgb(r, g, b)
            });
        CompanionSnapshot {
            language: self.lang(),
            palette: self.palette,
            title: current
                .as_ref()
                .map(|song| song.display_title().to_owned())
                .unwrap_or_else(|| self.t("Nothing playing", "暂无播放").to_owned()),
            artist: current
                .as_ref()
                .map(|song| song.display_artist().to_owned())
                .unwrap_or_default(),
            album: current
                .as_ref()
                .map(|song| song.display_album().to_owned())
                .unwrap_or_default(),
            playing: self.playing,
            has_song: current.is_some(),
            favorite: current.as_ref().is_some_and(|song| song.favorite),
            position: self.position().min(duration.max(0.0)),
            duration,
            volume: self.state.settings.volume,
            shuffle: self.shuffle,
            repeat: self.repeat,
            lyrics,
            lyrics_offset_ms,
            lyrics_translation: self.state.settings.lyrics_translation,
            lyrics_opacity: self.state.settings.lyrics_opacity,
            desktop_lyrics_font_size: self.state.settings.desktop_lyrics_font_size,
            desktop_lyrics_played_color: played_color,
            desktop_lyrics_unplayed_color: unplayed_color,
            lyrics_locked: self.state.settings.desktop_lyrics_locked,
            cover,
        }
    }

    fn handle_companion_actions(&mut self, ctx: &egui::Context) {
        for action in self.companions.take_actions() {
            desktop::log_line(&format!("companion {action:?}"));
            match action {
                CompanionAction::TogglePlay => self.toggle_play(),
                CompanionAction::Play => {
                    if !self.playing {
                        self.toggle_play();
                    }
                }
                CompanionAction::Pause => {
                    if self.playing {
                        self.toggle_play();
                    }
                }
                CompanionAction::Previous => self.prev_track(),
                CompanionAction::Next => self.next_track(false),
                CompanionAction::Seek(seconds) => self.seek_to(seconds),
                CompanionAction::CyclePlaybackMode => self.cycle_playback_mode(),
                CompanionAction::ToggleShuffle => self.toggle_shuffle(),
                CompanionAction::CycleRepeat => self.cycle_repeat(),
                CompanionAction::ToggleFavorite => {
                    if let Some(key) = self.current_key.clone() {
                        self.toggle_favorite(&key);
                    }
                }
                CompanionAction::ShowMain => {
                    self.state.settings.mini_player = false;
                    self.mark_dirty();
                    self.show_main_window(ctx);
                }
                CompanionAction::CloseMini => {
                    self.state.settings.mini_player = false;
                    self.mark_dirty();
                }
                CompanionAction::CloseLyrics => {
                    self.state.settings.desktop_lyrics = false;
                    self.mark_dirty();
                }
                CompanionAction::ToggleLyricsLock => self.toggle_desktop_lyrics_lock(),
                CompanionAction::OpenNowPlaying => {
                    self.state.settings.mini_player = false;
                    self.now_playing = true;
                    self.mark_dirty();
                    self.show_main_window(ctx);
                }
            }
        }
    }

    fn update_companions(&mut self, ctx: &egui::Context) {
        let lyrics_visible = self.state.settings.desktop_lyrics && self.screenshot.is_none();
        let mini_visible = self.state.settings.mini_player && self.screenshot.is_none();
        if !lyrics_visible && !mini_visible {
            self.companions.sync(None, ctx, false, false);
            return;
        }
        let snapshot = self.companion_snapshot(ctx);
        self.companions
            .sync(Some(snapshot), ctx, lyrics_visible, mini_visible);
    }

    /// The hidden heartbeat must reflect state changed later in the frame (for
    /// example a companion action that starts playback or marks a save dirty).
    fn sync_hidden_window_state(&self) {
        let busy = self.hidden_to_tray
            && (self.playing
                || self.scanning
                || self.scan_rx.is_some()
                || self.sleep_deadline.is_some()
                || self.dirty);
        if let Some(desktop) = &self.desktop {
            desktop.set_hidden(self.hidden_to_tray);
            desktop.set_heartbeat(busy);
        }
    }

    /// Tray menu, tray clicks and registered shortcuts all arrive here.
    /// Actions are queued by the native callbacks and handled on the UI thread.
    fn update_desktop(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        if self.desktop.is_none()
            && self.screenshot.is_none()
            && self.desktop_attempts < 3
            && Instant::now() >= self.desktop_next_try
        {
            self.desktop_attempts += 1;
            match DesktopIntegration::new(ctx, self.lang(), self.state.settings.global_hotkeys) {
                Ok(desktop) => {
                    self.desktop = Some(desktop);
                    self.desktop_error = None;
                }
                Err(error) => {
                    crate::console::log(format!("Desktop integration unavailable: {error}"));
                    self.desktop_error = Some(error);
                    self.desktop_next_try = Instant::now() + Duration::from_secs(2);
                }
            }
        }

        #[cfg(target_os = "windows")]
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = frame.window_handle() {
                if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                    let hwnd = win32.hwnd.get();
                    self.main_window_hwnd = hwnd;
                    self.companions.set_main_window(hwnd);
                    if let Some(desktop) = self.desktop.as_mut() {
                        desktop.set_main_window(hwnd);
                    }
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        let _ = frame;

        if self.desktop.is_some() {
            if let Some(desktop) = &mut self.desktop {
                desktop.set_hotkeys_enabled(self.state.settings.global_hotkeys);
                self.hotkey_error = desktop.hotkey_error().map(str::to_owned);
                self.media_error = desktop.media_error().map(str::to_owned);
            }
            let pending = self
                .desktop
                .as_ref()
                .map(DesktopIntegration::pending_actions)
                .unwrap_or(0);
            if pending > 0 {
                desktop::log_line(&format!("polling {pending} desktop action(s)"));
            }
            let actions = self
                .desktop
                .as_mut()
                .map(|desktop| desktop.poll_actions())
                .unwrap_or_default();
            for action in actions {
                self.handle_desktop_action(ctx, action);
            }
            let track = self.current_song().map(|song| {
                let title = song.display_title();
                let artist = song.display_artist();
                if artist.is_empty() {
                    title.to_owned()
                } else {
                    format!("{title} — {artist}")
                }
            });
            let language = self.lang();
            let playing = self.playing;
            let desktop_lyrics = self.state.settings.desktop_lyrics;
            let lyrics_locked = self.state.settings.desktop_lyrics_locked;
            let mini_player = self.state.settings.mini_player;
            let media = self.media_info();
            if let Some(desktop) = &mut self.desktop {
                desktop.sync(
                    language,
                    playing,
                    track.as_deref(),
                    desktop_lyrics,
                    lyrics_locked,
                    mini_player,
                );
                desktop.sync_media(&media);
            }
        }

        let tray_ready = self
            .desktop
            .as_ref()
            .is_some_and(|desktop| desktop.tray_ready());
        if self.desktop.is_some() {
            self.desktop_error = if tray_ready {
                None
            } else {
                Some(
                    self.t(
                        "The tray icon could not be registered, so close-to-tray stays off.",
                        "托盘图标注册失败，关闭到托盘暂不可用。",
                    )
                    .to_owned(),
                )
            };
        }

        let minimized = ctx.input(|input| input.viewport().minimized.unwrap_or(false));
        if minimized
            && !self.was_minimized
            && !self.hidden_to_tray
            && tray_ready
            && self.state.settings.minimize_to_tray
        {
            self.hide_to_tray(ctx);
        }
        self.was_minimized = minimized || self.hidden_to_tray;

        if ctx.input(|input| input.viewport().close_requested())
            && !self.quitting
            && !self.close_after_screenshot
            && self.state.settings.close_to_tray
            && tray_ready
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.hide_to_tray(ctx);
        }
    }

    fn handle_desktop_action(&mut self, ctx: &egui::Context, action: DesktopAction) {
        desktop::log_line(&format!(
            "apply {action:?} playing={} volume={:.2}",
            self.playing, self.state.settings.volume
        ));
        match action {
            DesktopAction::Show => self.show_main_window(ctx),
            DesktopAction::Play => {
                if !self.playing {
                    self.toggle_play();
                }
            }
            DesktopAction::Pause => {
                if self.playing {
                    self.toggle_play();
                }
            }
            DesktopAction::TogglePlay => self.toggle_play(),
            DesktopAction::Previous => self.prev_track(),
            DesktopAction::Next => self.next_track(false),
            DesktopAction::VolumeUp => self.adjust_volume(0.05),
            DesktopAction::VolumeDown => self.adjust_volume(-0.05),
            DesktopAction::ToggleDesktopLyrics => self.toggle_desktop_lyrics(),
            DesktopAction::ToggleLyricsLock => self.toggle_desktop_lyrics_lock(),
            DesktopAction::ToggleMiniPlayer => self.toggle_mini_player(),
            DesktopAction::Quit => {
                self.quitting = true;
                self.save_now();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        if !self
            .desktop
            .as_ref()
            .is_some_and(|desktop| desktop.tray_ready())
        {
            return;
        }
        self.hidden_to_tray = true;
        self.was_minimized = true;
        self.save_now();
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        ctx.request_repaint();
        desktop::log_line("window hidden to tray");
    }

    fn show_main_window(&mut self, ctx: &egui::Context) {
        self.hidden_to_tray = false;
        self.was_minimized = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.request_repaint();
        desktop::log_line("window shown from tray");
    }

    fn update_theme(&mut self, ctx: &egui::Context) {
        let system_dark = ctx.theme() == egui::Theme::Dark;
        let daylight = self.is_daylight();
        let key = (
            self.state.settings.theme,
            self.state.settings.accent,
            self.state.settings.theme_pack,
            system_dark,
            daylight,
        );
        if key != self.theme_key {
            let palette = if self.state.settings.theme_pack == ThemePack::Custom {
                self.custom_theme
                    .as_ref()
                    .map(|theme| theme.palette)
                    .unwrap_or_else(|| {
                        Palette::for_pack(
                            self.state.settings.theme_pack,
                            self.state.settings.theme,
                            self.state.settings.accent,
                            system_dark,
                            daylight,
                        )
                    })
            } else {
                Palette::for_pack(
                    self.state.settings.theme_pack,
                    self.state.settings.theme,
                    self.state.settings.accent,
                    system_dark,
                    daylight,
                )
            };
            self.palette = palette;
            theme::apply_style(ctx, self.palette);
            self.theme_key = key;
        }
    }

    /// Copy a chosen wallpaper into the data folder and apply the derived
    /// Custom palette immediately.
    pub fn apply_custom_wallpaper(&mut self, ctx: &egui::Context, source: PathBuf) {
        let extension = source
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("png")
            .to_ascii_lowercase();
        let dir = library::data_dir().join("themes");
        if std::fs::create_dir_all(&dir).is_err() {
            return;
        }
        let destination = dir.join(format!("custom-wallpaper.{extension}"));
        if std::fs::copy(&source, &destination).is_err() {
            return;
        }
        if let Some(theme) = load_custom_theme(ctx, &destination) {
            self.custom_theme = Some(theme);
            self.state.settings.custom_theme_image =
                Some(destination.to_string_lossy().to_string());
            self.state.settings.theme_pack = ThemePack::Custom;
            self.palette = self
                .custom_theme
                .as_ref()
                .map(|theme| theme.palette)
                .unwrap_or(self.palette);
            theme::apply_style(ctx, self.palette);
            self.mark_dirty();
        }
    }

    pub fn clear_custom_wallpaper(&mut self, ctx: &egui::Context) {
        self.custom_theme = None;
        self.state.settings.custom_theme_image = None;
        if self.state.settings.theme_pack == ThemePack::Custom {
            self.state.settings.theme_pack = ThemePack::Soft;
            self.palette = Palette::for_pack(
                ThemePack::Soft,
                self.state.settings.theme,
                self.state.settings.accent,
                ctx.theme() == egui::Theme::Dark,
                self.is_daylight(),
            );
            theme::apply_style(ctx, self.palette);
            self.theme_key = (
                self.state.settings.theme,
                self.state.settings.accent,
                self.state.settings.theme_pack,
                ctx.theme() == egui::Theme::Dark,
                self.is_daylight(),
            );
        }
        self.mark_dirty();
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let escape = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if escape {
            if self.modal.is_some() {
                self.modal = None;
            } else if self.queue_drawer {
                self.queue_drawer = false;
            } else if self.now_playing {
                self.now_playing = false;
            } else if !self.search.is_empty() {
                self.search.clear();
            }
            return;
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.toggle_play();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::ArrowRight)) {
            self.next_track(false);
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::ArrowLeft)) {
            self.prev_track();
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::F)) {
            self.search_focus = true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) && self.now_playing {
            self.next_track(false);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) && self.now_playing {
            self.prev_track();
        }
    }

    fn load_current_lyrics(&mut self) {
        let Some(song) = self.current_song().cloned() else {
            self.lyrics = None;
            self.lyrics_for = None;
            return;
        };
        if self.lyrics_for.as_deref() == Some(&song.key) {
            return;
        }
        self.lyrics_for = Some(song.key.clone());
        self.lyrics_fetcher
            .send(FetchCommand::Focus(song.key.clone()));
        self.lyrics_status.remove(&song.key);
        if self.is_remote_key(&song.key) {
            // Remote lyrics come from the phone; never write them into the PC
            // library or trigger the local online-lyrics writer for them.
            self.lyrics = match self.lan_lyrics_cache.get(&song.key).cloned() {
                Some(Some((text, _))) => Some(Arc::new(library::parse_lrc(&text))),
                Some(None) => None,
                None => {
                    self.request_lan_lyrics(&song);
                    None
                }
            };
            return;
        }
        self.lyrics = library::load_lyrics(&song).map(|text| Arc::new(library::parse_lrc(&text)));
        if self.lyrics.is_none() {
            self.maybe_auto_fetch_lyrics(&song);
        }
    }

    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        if self.screenshot.is_none() {
            return;
        }
        self.frame_count += 1;
        #[cfg(debug_assertions)]
        {
            let navigate_at = std::env::var("LILT_NAVIGATE_FRAME")
                .ok()
                .and_then(|value| value.parse::<u64>().ok())
                .unwrap_or(119);
            if self.frame_count == navigate_at {
                // Screenshot automation hook: capture a page/overlay transition
                // mid-fade.
                if let Ok(name) = std::env::var("LILT_NAVIGATE_PAGE") {
                    if name == "now" {
                        self.now_playing = true;
                    } else {
                        let page = match name.as_str() {
                            "songs" => Some(Page::Songs),
                            "favorites" => Some(Page::Favorites),
                            "albums" => Some(Page::Albums),
                            "artists" => Some(Page::Artists),
                            "settings" => Some(Page::Settings),
                            "folders" => Some(Page::Folders),
                            _ => None,
                        };
                        if let Some(page) = page {
                            self.navigate(page);
                        }
                    }
                }
                if std::env::var_os("LILT_ADD_TO_PLAYLIST").is_some() {
                    if let Some(key) = self.current_key.clone() {
                        self.open_add_to_playlist(vec![key]);
                    }
                }
                if std::env::var_os("LILT_QUEUE_DRAWER").is_some() {
                    self.queue_drawer = true;
                    self.queue_scroll_to_current = true;
                }
                // Screenshot automation for the virtualised song table: reveal
                // the playing row, or jump to an A-Z rail letter.
                if std::env::var_os("LILT_LOCATE").is_some() {
                    self.locate_current_song();
                } else if let Ok(letter) = std::env::var("LILT_JUMP_LETTER") {
                    if let Some(letter) = letter.chars().next() {
                        self.jump_letter = Some(letter);
                    }
                }
                if std::env::var_os("LILT_LYRICS_VERSIONS").is_some() {
                    if let Some(key) = self.current_key.clone() {
                        self.open_lyrics_search(&key);
                    }
                }
                if let Some(id) = std::env::var("LILT_OPEN_PLAYLIST")
                    .ok()
                    .and_then(|value| value.parse::<u64>().ok())
                {
                    if self.state.playlist_by_id(id).is_some() {
                        self.page = Page::Playlists;
                        self.open_playlist(id);
                    }
                }
                if let Some(id) = std::env::var("LILT_ADD_SONGS_TO_PLAYLIST")
                    .ok()
                    .and_then(|value| value.parse::<u64>().ok())
                {
                    if self.state.playlist_by_id(id).is_some() {
                        self.page = Page::Playlists;
                        self.open_playlist(id);
                        self.open_add_songs_to_playlist(id);
                    }
                }
            }
        }
        let scan_ready = !self.scanning && self.scan_rx.is_none();
        if self.frame_count >= 120 && scan_ready && !self.screenshot_requested {
            let wait = std::env::var("LILT_SCREENSHOT_WAIT")
                .ok()
                .and_then(|value| value.parse::<f32>().ok())
                .unwrap_or(0.0);
            if self.screenshot_started.elapsed().as_secs_f32() >= wait {
                self.screenshot_requested = true;
                if let Some(path) = self.screenshot.clone() {
                    let done = self.screenshot_done.clone();
                    ctx.request_screenshot(move |image| {
                        if let Some(parent) = path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        let width = image.size[0] as u32;
                        let height = image.size[1] as u32;
                        let mut bytes = Vec::with_capacity(image.pixels.len() * 4);
                        for pixel in &image.pixels {
                            bytes.extend_from_slice(&[pixel.r(), pixel.g(), pixel.b(), pixel.a()]);
                        }
                        if let Some(buffer) = image::RgbaImage::from_raw(width, height, bytes) {
                            let _ = buffer.save(&path);
                        }
                        done.store(true, std::sync::atomic::Ordering::SeqCst);
                    });
                }
                ctx.request_repaint();
            }
        }
        if self.screenshot_requested
            && self
                .screenshot_done
                .load(std::sync::atomic::Ordering::SeqCst)
            && !self.close_after_screenshot
        {
            self.screenshot_saved = self.screenshot.as_ref().is_some_and(|path| path.exists());
            self.close_after_screenshot = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}

fn cover_key(song: &Song) -> String {
    if song.key.starts_with(crate::lan::LAN_KEY_PREFIX) {
        return format!("remote:{}", song.key);
    }
    format!(
        "album:{}:{}",
        song.album.to_lowercase(),
        song.cover_path
            .as_ref()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_default()
    )
}

/// Consumes the pending gapless index only when Rodio reports that the
/// queued source actually started. Without this guard the UI can advance on
/// every frame while the old track is still playing.
fn take_pending_transition(pending: &mut Option<usize>, started: bool) -> Option<usize> {
    if started {
        pending.take()
    } else {
        None
    }
}

fn is_replace(policy: ConflictPolicy) -> bool {
    matches!(policy, ConflictPolicy::Replace)
}

fn record_recent_search(state: &mut Persisted, query: &str) -> bool {
    let query = query.trim();
    if query.is_empty() {
        return false;
    }
    state
        .recent_searches
        .retain(|value| !value.eq_ignore_ascii_case(query));
    state.recent_searches.insert(0, query.to_owned());
    state.recent_searches.truncate(12);
    true
}

/// Inserts `key` at the end of the pending "Play next" block right behind the
/// queue's current position, leaving the playhead untouched and allowing
/// duplicate entries. Returns the new index.
fn insert_after_pending(queue: &mut Queue, key: String, pending: usize, now: u64) -> usize {
    let after_current = queue.index.saturating_add(1).min(queue.songs.len());
    let insert_at = after_current.saturating_add(pending).min(queue.songs.len());
    queue.songs.insert(insert_at, key);
    queue.updated = now;
    insert_at
}

/// Peeks the next queued "Play next" item. The count is capped to the items
/// actually available after `current`; once the end is reached a stale count
/// is cleared so shuffle can resume normally.
fn pending_play_next_index(
    remaining: &mut usize,
    current: usize,
    queue_len: usize,
) -> Option<usize> {
    if *remaining == 0 {
        return None;
    }
    let available = queue_len.saturating_sub(current.saturating_add(1));
    if available == 0 {
        *remaining = 0;
        return None;
    }
    *remaining = (*remaining).min(available);
    Some(current + 1)
}

/// Updates the pending count after moving from `from` to `to`. A forward step
/// consumes one queued "Play next" item; any jump or restart clears the block.
fn consume_play_next(remaining: usize, from: usize, to: usize) -> usize {
    if remaining > 0 && to == from.saturating_add(1) {
        remaining - 1
    } else {
        0
    }
}

/// Adds `keys` to the end of the active queue without touching the playhead.
/// The active queue keeps its saved order and duplicate entries, matching the
/// Android live queue. When there is no active queue, a plain one is created
/// and activated without starting playback.
fn append_to_active_queue_state(
    state: &mut Persisted,
    keys: Vec<String>,
    default_name: &str,
    now: u64,
) -> (usize, bool) {
    let added = keys.len();
    if added == 0 {
        return (0, false);
    }
    if let Some(queue) = state
        .queues
        .iter_mut()
        .find(|queue| queue.id == state.active_queue)
    {
        let was_empty = queue.songs.is_empty();
        queue.songs.extend(keys);
        if was_empty {
            queue.index = 0;
            queue.position = 0.0;
        }
        queue.updated = now;
        return (added, false);
    }
    let mut evicted_oldest = false;
    let saved_count = state
        .queues
        .iter()
        .filter(|queue| queue.id != crate::lan::LAN_QUEUE_ID)
        .count();
    if saved_count >= MAX_QUEUES {
        if let Some(victim) = state
            .queues
            .iter()
            .filter(|queue| queue.id != crate::lan::LAN_QUEUE_ID)
            .min_by_key(|q| q.id)
            .map(|q| q.id)
        {
            state.queues.retain(|q| q.id != victim);
            evicted_oldest = true;
        }
    }
    let base = default_name.trim();
    let base = if base.is_empty() { "Play queue" } else { base };
    let mut name = base.to_owned();
    let mut suffix = 2;
    while state.queues.iter().any(|queue| queue.name == name) {
        name = format!("{base} {suffix}");
        suffix += 1;
    }
    let id = state.alloc_id();
    state.queues.push(Queue {
        id,
        name,
        songs: keys,
        index: 0,
        position: 0.0,
        updated: now,
    });
    state.active_queue = id;
    (added, evicted_oldest)
}

fn dedupe_songs(keys: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    keys.into_iter()
        .filter(|key| seen.insert(key.clone()))
        .collect()
}

/// Mixed startup entropy for shuffle. Without this every launch used the same
/// seed and therefore produced exactly the same "random" order.
fn seed_rng() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0x9e37_79b9_7f4a_7c15);
    let mut seed = nanos ^ (std::process::id() as u64).rotate_left(32) ^ 0xa076_1d64_78bd_642f;
    seed = (seed ^ (seed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    seed = (seed ^ (seed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    seed ^ (seed >> 31)
}

fn next_random_value(state: &mut u64, max: usize) -> usize {
    if max == 0 {
        return 0;
    }
    // SplitMix64. The previous LCG started from a fixed constant on every
    // launch, which made each "random" run reproduce the same sequence.
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut value = *state;
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^= value >> 31;
    (value as usize) % max
}

/// Builds one stable shuffle order for a queue. The current song stays first
/// (so next/previous can walk the same order) and every other index is shuffled
/// once with Fisher-Yates. This mirrors Kugou's `RebuildShuffleBuffer`.
fn build_shuffle_order(current: usize, queue_len: usize, rng_state: &mut u64) -> Vec<usize> {
    if queue_len == 0 {
        return Vec::new();
    }
    let current = current.min(queue_len - 1);
    let mut order = Vec::with_capacity(queue_len);
    order.push(current);
    if queue_len > 1 {
        let mut rest: Vec<usize> = (0..queue_len).filter(|&index| index != current).collect();
        for i in (1..rest.len()).rev() {
            let j = next_random_value(rng_state, i + 1);
            rest.swap(i, j);
        }
        order.extend(rest);
    }
    order
}

/// Stable hash of the active queue id and its song order. The shuffle order is
/// rebuilt whenever the queue is switched, replaced, merged, reordered or
/// trimmed.
fn queue_shuffle_key(queue: &Queue) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64 ^ queue.id;
    for key in &queue.songs {
        for byte in key.as_bytes() {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x100_0000_01b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    hash
}

fn sanitize_file(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                c
            } else if c.is_alphanumeric() {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "playlist".to_owned()
    } else {
        trimmed.to_owned()
    }
}

pub fn filter_and_sort(
    songs: &[Song],
    query: &str,
    sort: SortMode,
    desc: bool,
    playlist: Option<&[String]>,
    folder: Option<&Path>,
) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let allowed: Option<HashSet<&str>> =
        playlist.map(|keys| keys.iter().map(|k| k.as_str()).collect());
    let mut indices: Vec<usize> = songs
        .iter()
        .enumerate()
        .filter(|(_, song)| {
            if let Some(folder) = folder {
                if !path_under(&song.path, folder) {
                    return false;
                }
            }
            if let Some(allowed) = &allowed {
                if !allowed.contains(song.key.as_str()) {
                    return false;
                }
            }
            if query.is_empty() {
                return true;
            }
            song.display_title().to_lowercase().contains(&query)
                || song.display_artist().to_lowercase().contains(&query)
                || song.display_album().to_lowercase().contains(&query)
                || song.genre.to_lowercase().contains(&query)
                || song
                    .folder()
                    .to_string_lossy()
                    .to_lowercase()
                    .contains(&query)
        })
        .map(|(index, _)| index)
        .collect();
    sort_song_indices(songs, indices, sort, desc)
}

/// Sorts an arbitrary subset of song indices with the same text collation as
/// the library list. Folder pages use this so their rows follow the selected
/// sort mode without changing the main library preference.
pub fn sort_song_indices(
    songs: &[Song],
    indices: Vec<usize>,
    sort: SortMode,
    desc: bool,
) -> Vec<usize> {
    sort_song_indices_for(songs, indices, sort, desc, false)
}

/// Sorts the Favorites subset. `DateAdded` means when a song was favorited
/// here; library and folder lists keep using the time it entered the library.
pub fn sort_favorite_indices(
    songs: &[Song],
    indices: Vec<usize>,
    sort: SortMode,
    desc: bool,
) -> Vec<usize> {
    sort_song_indices_for(songs, indices, sort, desc, true)
}

fn sort_song_indices_for(
    songs: &[Song],
    mut indices: Vec<usize>,
    sort: SortMode,
    desc: bool,
    favorites: bool,
) -> Vec<usize> {
    // Precompute the expensive pinyin keys once per song instead of locking the
    // global collation cache on every comparison.
    match sort {
        SortMode::Title => {
            if desc {
                indices.sort_by_cached_key(|&i| {
                    std::cmp::Reverse(pinyin_sort_key(songs[i].display_title()))
                });
            } else {
                indices.sort_by_cached_key(|&i| pinyin_sort_key(songs[i].display_title()));
            }
        }
        SortMode::Artist => {
            if desc {
                indices.sort_by_cached_key(|&i| {
                    let song = &songs[i];
                    std::cmp::Reverse((
                        pinyin_sort_key(song.display_artist()),
                        pinyin_sort_key(song.display_album()),
                        song.track,
                    ))
                });
            } else {
                indices.sort_by_cached_key(|&i| {
                    let song = &songs[i];
                    (
                        pinyin_sort_key(song.display_artist()),
                        pinyin_sort_key(song.display_album()),
                        song.track,
                    )
                });
            }
        }
        SortMode::Album => {
            if desc {
                indices.sort_by_cached_key(|&i| {
                    let song = &songs[i];
                    std::cmp::Reverse((
                        pinyin_sort_key(song.display_album()),
                        song.disc,
                        song.track,
                        pinyin_sort_key(song.display_title()),
                    ))
                });
            } else {
                indices.sort_by_cached_key(|&i| {
                    let song = &songs[i];
                    (
                        pinyin_sort_key(song.display_album()),
                        song.disc,
                        song.track,
                        pinyin_sort_key(song.display_title()),
                    )
                });
            }
        }
        SortMode::Duration => {
            indices.sort_by(|a, b| {
                let ordering = songs[*a]
                    .duration
                    .partial_cmp(&songs[*b].duration)
                    .unwrap_or(std::cmp::Ordering::Equal);
                if desc {
                    ordering.reverse()
                } else {
                    ordering
                }
            });
        }
        SortMode::DateAdded => {
            if desc {
                indices.sort_by_cached_key(|&i| {
                    std::cmp::Reverse(if favorites {
                        songs[i].favorite_at
                    } else {
                        songs[i].added
                    })
                });
            } else {
                indices.sort_by_cached_key(|&i| {
                    if favorites {
                        songs[i].favorite_at
                    } else {
                        songs[i].added
                    }
                });
            }
        }
        SortMode::LastPlayed => {
            if desc {
                indices
                    .sort_by_cached_key(|&i| std::cmp::Reverse(songs[i].last_played.unwrap_or(0)));
            } else {
                indices.sort_by_cached_key(|&i| songs[i].last_played.unwrap_or(0));
            }
        }
        SortMode::Plays => {
            if desc {
                indices.sort_by_cached_key(|&i| std::cmp::Reverse(songs[i].play_count));
            } else {
                indices.sort_by_cached_key(|&i| songs[i].play_count);
            }
        }
        SortMode::Track => {
            if desc {
                indices.sort_by_cached_key(|&i| {
                    let song = &songs[i];
                    std::cmp::Reverse((
                        song.disc,
                        song.track,
                        pinyin_sort_key(song.display_title()),
                    ))
                });
            } else {
                indices.sort_by_cached_key(|&i| {
                    let song = &songs[i];
                    (song.disc, song.track, pinyin_sort_key(song.display_title()))
                });
            }
        }
        SortMode::Filename => {
            let filename_key = |song: &Song| {
                song.path
                    .file_name()
                    .map(|name| pinyin_sort_key(&name.to_string_lossy()))
            };
            if desc {
                indices.sort_by_cached_key(|&i| std::cmp::Reverse(filename_key(&songs[i])));
            } else {
                indices.sort_by_cached_key(|&i| filename_key(&songs[i]));
            }
        }
    }
    indices
}

#[derive(Clone, Debug, Default)]
pub struct SearchResults {
    pub songs: Vec<usize>,
    pub albums: Vec<usize>,
    pub artists: Vec<usize>,
    pub folders: Vec<PathBuf>,
    pub playlists: Vec<u64>,
}

impl eframe::App for LiltApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Windows desktop lyrics are layered windows: unlocked uses a constant
        // alpha and locked keys pure black out of the window. Other platforms
        // use the regular transparent-window path.
        #[cfg(target_os = "windows")]
        {
            [0.0, 0.0, 0.0, 1.0]
        }
        #[cfg(not(target_os = "windows"))]
        {
            [0.0, 0.0, 0.0, 0.0]
        }
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let perf_started = self.perf_enabled.then(Instant::now);
        let now = Instant::now();
        let dt = self
            .last_logic_at
            .map(|last| now.duration_since(last).as_secs_f64().min(0.1))
            .unwrap_or(0.0);
        self.last_logic_at = Some(now);
        if self.playing {
            self.visual_time += dt;
        }
        self.apply_window_geometry(ctx);
        self.update_desktop(ctx, frame);
        self.handle_companion_actions(ctx);
        self.update_theme(ctx);
        self.sync_library_watcher(ctx);
        self.poll_library_watcher(ctx);
        self.poll_scan();
        self.poll_lyrics_fetch();
        self.poll_lan(ctx);
        self.update_sleep_timer();
        self.update_play_fade();
        self.update_playback();
        self.poll_update();
        self.handle_shortcuts(ctx);
        self.load_current_lyrics();
        self.track_transition_state();
        if let Some(toast) = &self.toast {
            if toast.born.elapsed() > Duration::from_millis(1900) {
                self.toast = None;
            }
        }
        self.maybe_save();
        self.sync_hidden_window_state();

        let hidden = self.hidden_to_tray
            || ctx.input(|input| input.viewport().minimized.unwrap_or(false))
            || ctx.input(|input| input.viewport().occluded.unwrap_or(false));
        if self.screenshot.is_some() {
            // Screenshot runs use an inactive, always-at-the-bottom window.
            // eframe 0.37 skips UI passes for occluded windows, so ask for
            // painted passes until the capture callback has fired.
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        }
        if hidden
            && (self.state.settings.mini_player || self.state.settings.desktop_lyrics)
            && !self.companions.any_visible()
        {
            // A companion toggled from the tray has no descendant viewport yet,
            // so eframe would otherwise run only this logic pass and never
            // create the window. Ask for one real root pass.
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        }

        // Keep one delayed frame scheduled while a settings/lyric edit is waiting
        // for `maybe_save`, even when playback is paused and nothing else repaints.
        let lan_active = matches!(
            self.lan.ui.status,
            crate::lan::LanStatus::Connecting
                | crate::lan::LanStatus::Connected
                | crate::lan::LanStatus::Reconnecting
        ) || self.lan.ui.discovering
            || self.lan.ui.session.is_some()
            || self.lan_pending_media.is_some()
            || !self.lan.ui.downloads.is_empty()
            || !self.lan_lyrics_inflight.is_empty()
            || !self.lan_cover_inflight.is_empty();
        if self.dirty
            || self.playing
            || self.scanning
            || self.sleep_deadline.is_some()
            || self.scan_rx.is_some()
            || !self.lyrics_inflight.is_empty()
            || self.update_rx.is_some()
            || lan_active
            || (self.desktop.is_none() && self.screenshot.is_none() && self.desktop_attempts < 3)
        {
            ctx.request_repaint_after(Duration::from_millis(if self.now_playing {
                100
            } else {
                200
            }));
        }
        if let Some(started) = perf_started {
            self.perf_logic_ms += started.elapsed().as_secs_f64() * 1000.0;
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let perf_started = self.perf_enabled.then(Instant::now);
        let ctx = ui.ctx().clone();
        let force_render = self.screenshot.is_some();
        let hidden = !force_render
            && (self.hidden_to_tray
                || ctx.input(|input| input.viewport().minimized.unwrap_or(false))
                || ctx.input(|input| input.viewport().occluded.unwrap_or(false)));
        // A hidden root may still be ticked so its floating companions survive;
        // skip the full page layout in that case. Screenshot runs always render
        // even if the always-at-the-bottom window is technically occluded.
        if !hidden {
            crate::ui::render(self, ui);
        }
        self.update_companions(&ctx);
        self.remember_window_geometry(&ctx);
        self.remember_companion_geometry();
        self.handle_screenshot(&ctx);
        if self.now_playing && !hidden && self.screenshot.is_none() {
            // Keep display cadence only while something on the player page is
            // actually moving: playback, entrance, a drag, or the page fade.
            // A paused player is stationary and must not request 60 fps frames.
            let enter_running = self.now_playing_since.is_some_and(|started| {
                started.elapsed().as_secs_f32() < crate::ui::motion::PLAYER_ENTER_SECONDS + 0.02
            });
            if self.playing
                || enter_running
                || self.page_transition_at.is_some()
                || ctx.egui_is_using_pointer()
            {
                ctx.request_repaint();
            }
        }
        if self.page_transition_at.is_some() && !hidden {
            ctx.request_repaint();
        }
        if self.close_after_screenshot {
            ctx.request_repaint();
        }
        if let Some(started) = perf_started {
            self.perf_ui_ms += started.elapsed().as_secs_f64() * 1000.0;
            self.perf_frames += 1;
            let elapsed = self.perf_window_start.elapsed();
            if elapsed >= Duration::from_secs(1) {
                let fps = self.perf_frames as f64 / elapsed.as_secs_f64();
                let msg = format!(
                    "perf: {:.1} fps, logic {:.2} ms/frame, ui {:.2} ms/frame",
                    fps,
                    self.perf_logic_ms / self.perf_frames as f64,
                    self.perf_ui_ms / self.perf_frames as f64
                );
                crate::console::log(&msg);
                eprintln!("{msg}");
                self.perf_frames = 0;
                self.perf_logic_ms = 0.0;
                self.perf_ui_ms = 0.0;
                self.perf_window_start = Instant::now();
            }
        }
    }
}

impl Drop for LiltApp {
    fn drop(&mut self) {
        if self
            .current_key
            .as_deref()
            .is_some_and(|key| self.is_remote_key(key))
        {
            self.lan_finish_play_instance();
        }
        let _ = library::save_state(&self.state);
        crate::console::shutdown();
    }
}

fn retain_visible_songs(songs: &mut Vec<Song>, removed: &[String]) {
    if !removed.is_empty() {
        songs.retain(|song| !removed.iter().any(|key| key == &song.key));
    }
}

/// Drops every playlist and queue reference to `key` and returns the active
/// queue's new index when its current track was the removed song.
fn remove_song_references(
    state: &mut Persisted,
    key: &str,
    active_was_current: bool,
) -> Option<usize> {
    for playlist in &mut state.playlists {
        if playlist.songs.iter().any(|item| item == key) {
            playlist.songs.retain(|item| item != key);
            playlist.updated = now_secs();
        }
    }
    let mut active_next_index = None;
    for queue in &mut state.queues {
        if !queue.songs.iter().any(|item| item == key) {
            continue;
        }
        let before_index = queue.index;
        let removed_current = queue
            .songs
            .get(before_index)
            .is_some_and(|item| item == key);
        let mut next_songs = Vec::with_capacity(queue.songs.len());
        let mut next_index = 0usize;
        for (index, item) in queue.songs.iter().enumerate() {
            if item == key {
                continue;
            }
            if index < before_index {
                next_index += 1;
            }
            next_songs.push(item.clone());
        }
        queue.songs = next_songs;
        queue.index = if queue.songs.is_empty() {
            0
        } else {
            next_index.min(queue.songs.len() - 1)
        };
        if removed_current || queue.songs.is_empty() {
            queue.position = 0.0;
        }
        queue.updated = now_secs();
        if queue.id == state.active_queue && active_was_current {
            active_next_index = if queue.songs.is_empty() {
                None
            } else {
                Some(queue.index)
            };
        }
    }
    active_next_index
}

fn position_changed(old: Option<[f32; 2]>, new: [f32; 2]) -> bool {
    old.map_or(true, |value| {
        (value[0] - new[0]).abs() > 0.5 || (value[1] - new[1]).abs() > 0.5
    })
}

fn size_changed(old: Option<[f32; 2]>, new: [f32; 2]) -> bool {
    old.map_or(true, |value| {
        (value[0] - new[0]).abs() > 0.5 || (value[1] - new[1]).abs() > 0.5
    })
}

fn missing_file_entry(state: &Persisted, key: &str) -> MissingFile {
    let extra = state.songs.get(key);
    let file_name = Path::new(key)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(key);
    MissingFile {
        key: key.to_owned(),
        title: extra
            .and_then(|extra| extra.title.clone())
            .unwrap_or_else(|| file_name.to_owned()),
        path: key.to_owned(),
        playlists: Vec::new(),
        queues: Vec::new(),
        favorite: extra.map(|extra| extra.favorite).unwrap_or(false),
        lyrics: extra.map(|extra| extra.lyrics.is_some()).unwrap_or(false),
        bookmarks: extra.map(|extra| extra.bookmarks.len()).unwrap_or(0),
        plays: extra.map(|extra| extra.play_count).unwrap_or(0),
    }
}

fn apply_relink(
    state: &mut Persisted,
    songs: &mut Vec<Song>,
    current_key: &mut Option<String>,
    selected: &mut HashSet<String>,
    old_key: &str,
    song: Song,
) {
    let new_key = song.key.clone();
    replace_missing_reference(state, old_key, &new_key);
    if let Some(extra) = state.songs.remove(old_key) {
        state.songs.entry(new_key.clone()).or_insert(extra);
    }
    if current_key.as_deref() == Some(old_key) {
        *current_key = Some(new_key.clone());
    }
    if selected.remove(old_key) {
        selected.insert(new_key.clone());
    }
    songs.retain(|existing| existing.key != old_key && existing.key != new_key);
    songs.push(song);
}

/// Rewrites playlist and queue references without touching the scanned songs.
pub fn replace_missing_reference(state: &mut Persisted, old_key: &str, new_key: &str) -> bool {
    let mut any = false;
    for playlist in &mut state.playlists {
        if replace_key(&mut playlist.songs, old_key, new_key) {
            playlist.updated = now_secs();
            any = true;
        }
    }
    for queue in &mut state.queues {
        let current = queue.songs.get(queue.index).cloned();
        if !replace_key(&mut queue.songs, old_key, new_key) {
            continue;
        }
        any = true;
        queue.updated = now_secs();
        let target = match current {
            Some(key) if key == old_key => new_key.to_owned(),
            Some(key) => key,
            None => continue,
        };
        if let Some(index) = queue.songs.iter().position(|key| key == &target) {
            queue.index = index;
        }
        if queue.index >= queue.songs.len() {
            queue.index = 0;
        }
    }
    any
}

fn replace_key(keys: &mut Vec<String>, old_key: &str, new_key: &str) -> bool {
    if !keys.iter().any(|key| key == old_key) {
        return false;
    }
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(keys.len());
    for key in keys.drain(..) {
        let key = if key == old_key {
            new_key.to_owned()
        } else {
            key
        };
        if seen.insert(key.clone()) {
            out.push(key);
        }
    }
    *keys = out;
    true
}

fn ab_loop_target(ab: Option<AbLoop>, position: f64) -> Option<f64> {
    let ab = ab?;
    let end = ab.b?;
    if position >= end {
        Some(ab.a)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_searches_dedupe_newest_first_and_cap_at_twelve() {
        let mut state = Persisted::default();
        for index in 0..14 {
            assert!(record_recent_search(&mut state, &format!("query {index}")));
        }
        assert_eq!(state.recent_searches.len(), 12);
        assert_eq!(
            state.recent_searches.first().map(String::as_str),
            Some("query 13")
        );
        assert_eq!(
            state.recent_searches.last().map(String::as_str),
            Some("query 2")
        );
        assert!(record_recent_search(&mut state, "  QUERY 5  "));
        assert_eq!(state.recent_searches.len(), 12);
        assert_eq!(
            state.recent_searches.first().map(String::as_str),
            Some("QUERY 5")
        );
        assert_eq!(
            state
                .recent_searches
                .iter()
                .filter(|value| value.eq_ignore_ascii_case("query 5"))
                .count(),
            1
        );
        assert!(!record_recent_search(&mut state, "   "));
    }

    #[test]
    fn removing_song_prunes_references_and_keeps_queue_playhead() {
        let mut state = Persisted::default();
        state.playlists.push(Playlist {
            id: 1,
            name: "List".to_owned(),
            songs: vec!["a".to_owned(), "b".to_owned(), "c".to_owned()],
            created: 1,
            updated: 1,
        });
        state.queues.push(Queue {
            id: 10,
            name: "Active".to_owned(),
            songs: vec!["a".to_owned(), "b".to_owned(), "c".to_owned()],
            index: 1,
            position: 12.5,
            updated: 1,
        });
        state.queues.push(Queue {
            id: 11,
            name: "Other".to_owned(),
            songs: vec!["x".to_owned(), "a".to_owned(), "y".to_owned()],
            index: 2,
            position: 7.0,
            updated: 1,
        });
        state.active_queue = 10;

        assert_eq!(remove_song_references(&mut state, "b", true), Some(1));
        assert_eq!(state.playlists[0].songs, vec!["a", "c"]);
        assert_eq!(state.queues[0].songs, vec!["a", "c"]);
        assert_eq!(state.queues[0].index, 1);
        assert_eq!(state.queues[0].position, 0.0);

        assert_eq!(remove_song_references(&mut state, "a", false), None);
        assert_eq!(state.queues[0].songs, vec!["c"]);
        assert_eq!(state.queues[0].index, 0);
        assert_eq!(state.queues[1].songs, vec!["x", "y"]);
        assert_eq!(state.queues[1].index, 1);
        assert_eq!(state.queues[1].position, 7.0);

        assert_eq!(remove_song_references(&mut state, "c", true), None);
        assert!(state.queues[0].songs.is_empty());
        assert_eq!(state.queues[0].index, 0);
        assert_eq!(state.queues[0].position, 0.0);
    }

    #[test]
    fn play_next_inserts_append_in_fifo_order_after_existing_block() {
        let mut queue = Queue {
            id: 1,
            name: "Active".to_owned(),
            songs: vec!["p".to_owned(), "a".to_owned(), "b".to_owned()],
            index: 0,
            position: 12.5,
            updated: 1,
        };
        // First play-next: right after P.
        assert_eq!(insert_after_pending(&mut queue, "x".to_owned(), 0, 99), 1);
        // Second and third append after X, keeping FIFO order.
        assert_eq!(insert_after_pending(&mut queue, "y".to_owned(), 1, 100), 2);
        assert_eq!(insert_after_pending(&mut queue, "z".to_owned(), 2, 101), 3);
        assert_eq!(queue.songs, vec!["p", "x", "y", "z", "a", "b"]);
        assert_eq!(queue.index, 0);
        assert_eq!(queue.position, 12.5);
        assert_eq!(queue.updated, 101);
        // Duplicate entries are allowed and still append at the block's end.
        assert_eq!(insert_after_pending(&mut queue, "x".to_owned(), 3, 102), 4);
        assert_eq!(queue.songs, vec!["p", "x", "y", "z", "x", "a", "b"]);

        // Once the playhead reaches X (remaining Y Z X), a new item still
        // appends after the whole pending block.
        queue.index = 1;
        assert_eq!(insert_after_pending(&mut queue, "w".to_owned(), 3, 103), 5);
        assert_eq!(queue.songs, vec!["p", "x", "y", "z", "x", "w", "a", "b"]);
        assert_eq!(queue.index, 1);
    }

    #[test]
    fn pending_play_next_candidate_stays_linear_and_clears_at_end() {
        let mut remaining = 2;
        assert_eq!(pending_play_next_index(&mut remaining, 0, 4), Some(1));
        assert_eq!(remaining, 2);
        // Counts beyond the available tail are capped instead of overflowing.
        let mut stale = 5;
        assert_eq!(pending_play_next_index(&mut stale, 1, 4), Some(2));
        assert_eq!(stale, 2);
        assert_eq!(pending_play_next_index(&mut stale, 3, 4), None);
        assert_eq!(stale, 0);
        let mut none = 0;
        assert_eq!(pending_play_next_index(&mut none, 0, 4), None);
    }

    #[test]
    fn consume_play_next_only_advances_on_forward_steps() {
        assert_eq!(consume_play_next(3, 0, 1), 2);
        assert_eq!(consume_play_next(2, 1, 2), 1);
        assert_eq!(consume_play_next(1, 2, 3), 0);
        // Jumping elsewhere, restarting, or going back clears the block.
        assert_eq!(consume_play_next(2, 0, 2), 0);
        assert_eq!(consume_play_next(2, 2, 2), 0);
        assert_eq!(consume_play_next(2, 2, 1), 0);
        assert_eq!(consume_play_next(0, 0, 1), 0);
    }

    #[test]
    fn add_to_active_queue_appends_duplicates_and_keeps_playhead() {
        let mut state = Persisted::default();
        state.queues.push(Queue {
            id: 1,
            name: "Active".to_owned(),
            songs: vec!["a".to_owned(), "b".to_owned()],
            index: 1,
            position: 12.5,
            updated: 1,
        });
        state.queues.push(Queue {
            id: 2,
            name: "Other".to_owned(),
            songs: vec!["z".to_owned()],
            index: 0,
            position: 0.0,
            updated: 1,
        });
        state.active_queue = 1;
        let (added, evicted) = append_to_active_queue_state(
            &mut state,
            vec!["c".to_owned(), "b".to_owned(), "c".to_owned()],
            "Play queue",
            99,
        );
        assert_eq!(added, 3);
        assert!(!evicted);
        assert_eq!(state.active_queue, 1);
        assert_eq!(
            state.queues[0].songs,
            vec!["a", "b", "c", "b", "c"]
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        );
        assert_eq!(state.queues[0].index, 1);
        assert_eq!(state.queues[0].position, 12.5);
        assert_eq!(state.queues[0].updated, 99);
        assert_eq!(state.queues[1].songs, vec!["z".to_owned()]);
        assert_eq!(state.queues[1].updated, 1);
    }

    #[test]
    fn add_to_active_queue_creates_plain_queue_without_playhead() {
        let mut state = Persisted::default();
        let (added, evicted) = append_to_active_queue_state(
            &mut state,
            vec!["a".to_owned(), "a".to_owned()],
            "播放队列",
            77,
        );
        assert_eq!(added, 2);
        assert!(!evicted);
        assert_eq!(state.queues.len(), 1);
        let queue = &state.queues[0];
        assert_eq!(queue.name, "播放队列");
        assert_eq!(queue.songs, vec!["a".to_owned(), "a".to_owned()]);
        assert_eq!(queue.index, 0);
        assert_eq!(queue.position, 0.0);
        assert_eq!(queue.updated, 77);
        assert_eq!(state.active_queue, queue.id);
    }

    #[test]
    fn queue_dedupe_keeps_first_order() {
        let keys = vec![
            "a".to_owned(),
            "b".to_owned(),
            "a".to_owned(),
            "c".to_owned(),
            "b".to_owned(),
        ];
        assert_eq!(dedupe_songs(keys), vec!["a", "b", "c"]);
    }

    fn sortable_song(key: &str, added: u64, favorite: bool, favorite_at: u64) -> Song {
        Song {
            key: key.to_owned(),
            path: PathBuf::from(key),
            title: key.to_owned(),
            artist: String::new(),
            album: String::new(),
            album_artist: String::new(),
            genre: String::new(),
            year: String::new(),
            track: 0,
            disc: 0,
            duration: 60.0,
            sample_rate: 44_100,
            channels: 2,
            bitrate: 128,
            format: "mp3".to_owned(),
            size: 1,
            modified: added,
            added,
            favorite,
            favorite_at,
            play_count: 0,
            last_played: None,
            last_position: 0.0,
            lyrics_override: None,
            lyrics_source: LyricsSource::Local,
            lyrics_provider: String::new(),
            lyrics_autofetch: true,
            cover_path: None,
            replay_gain: None,
            bookmarks: Vec::new(),
        }
    }

    #[test]
    fn favorites_sort_by_favorite_time_while_library_sorts_by_added_time() {
        // Library order (added): b newest, then c, then a.
        // Favorite order (favorited): a newest, then c, then b.
        let songs = vec![
            sortable_song("a", 100, true, 900),
            sortable_song("b", 300, true, 0),
            sortable_song("c", 200, true, 500),
        ];
        let all: Vec<usize> = (0..songs.len()).collect();
        let library = sort_song_indices(&songs, all.clone(), SortMode::DateAdded, true);
        assert_eq!(library, vec![1, 2, 0]);
        let favorites = sort_favorite_indices(&songs, all, SortMode::DateAdded, true);
        // Legacy favorite "b" uses its library added time (300) as fallback.
        assert_eq!(favorites, vec![0, 2, 1]);
    }

    #[test]
    fn shuffle_order_starts_with_current_and_contains_every_song_once() {
        let len = 12;
        let current = 5;
        let mut rng = 0x1234_5678_9abc_def0;
        let order = build_shuffle_order(current, len, &mut rng);
        assert_eq!(order.len(), len);
        assert_eq!(order[0], current);
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..len).collect::<Vec<_>>());
    }

    #[test]
    fn shuffle_next_then_previous_returns_to_the_same_song() {
        let len = 8;
        let mut rng = 0x0bad_c0de_dead_beef;
        let order = build_shuffle_order(3, len, &mut rng);
        let first_next = order[1];
        let second_next = order[2];
        // Next: cursor 0 -> 1 -> 2.
        assert_eq!(order[1], first_next);
        assert_eq!(order[2], second_next);
        // Previous: cursor 2 -> 1 returns the song that was playing before.
        assert_eq!(order[1], first_next);
        // Previous again: cursor 1 -> 0 returns the original current song.
        assert_eq!(order[0], 3);
    }

    #[test]
    fn shuffle_order_plays_every_song_once_before_wrapping() {
        let len = 12;
        let mut rng = 0xfeed_face_cafe_beef;
        let order = build_shuffle_order(0, len, &mut rng);
        let mut played = Vec::with_capacity(len);
        let mut pos = 0;
        for _ in 0..len {
            played.push(order[pos]);
            pos = (pos + 1) % len;
        }
        played.sort_unstable();
        assert_eq!(played, (0..len).collect::<Vec<_>>());
    }

    #[test]
    fn queue_shuffle_key_tracks_queue_and_song_order() {
        let queue = |id, songs: &[&str]| Queue {
            id,
            name: "Queue".to_owned(),
            songs: songs.iter().map(|song| (*song).to_owned()).collect(),
            index: 0,
            position: 0.0,
            updated: 0,
        };
        let a = queue_shuffle_key(&queue(1, &["a", "b", "c"]));
        let b = queue_shuffle_key(&queue(1, &["b", "a", "c"]));
        let c = queue_shuffle_key(&queue(2, &["a", "b", "c"]));
        assert_ne!(a, b);
        assert_ne!(a, c);
        assert_eq!(a, queue_shuffle_key(&queue(1, &["a", "b", "c"])));
    }

    #[test]
    fn pending_transition_waits_for_the_queued_source() {
        let mut pending = Some(7);
        assert_eq!(take_pending_transition(&mut pending, false), None);
        assert_eq!(pending, Some(7));
        assert_eq!(take_pending_transition(&mut pending, true), Some(7));
        assert_eq!(pending, None);
    }

    #[test]
    fn max_queue_matches_target() {
        assert_eq!(MAX_QUEUES, 20);
    }

    #[test]
    fn ab_loop_waits_for_b_and_jumps_at_the_end() {
        assert_eq!(ab_loop_target(None, 5.0), None);
        assert_eq!(
            ab_loop_target(Some(AbLoop { a: 10.0, b: None }), 12.0),
            None
        );
        assert_eq!(
            ab_loop_target(
                Some(AbLoop {
                    a: 10.0,
                    b: Some(20.0)
                }),
                19.9
            ),
            None
        );
        assert_eq!(
            ab_loop_target(
                Some(AbLoop {
                    a: 10.0,
                    b: Some(20.0)
                }),
                20.0
            ),
            Some(10.0)
        );
    }

    #[test]
    fn relinking_rewrites_playlists_and_queues_without_duplicates() {
        let mut state = Persisted::default();
        state.playlists.push(Playlist {
            id: 1,
            name: "Moved".to_owned(),
            songs: vec![
                "old.mp3".to_owned(),
                "keep.mp3".to_owned(),
                "old.mp3".to_owned(),
            ],
            created: 1,
            updated: 2,
        });
        state.queues.push(Queue {
            id: 2,
            name: "Evening".to_owned(),
            songs: vec!["keep.mp3".to_owned(), "old.mp3".to_owned()],
            index: 1,
            position: 12.0,
            updated: 3,
        });
        assert!(replace_missing_reference(&mut state, "old.mp3", "new.mp3"));
        assert_eq!(state.playlists[0].songs, vec!["new.mp3", "keep.mp3"]);
        assert_eq!(state.queues[0].songs, vec!["keep.mp3", "new.mp3"]);
        assert_eq!(state.queues[0].index, 1);
        assert!(!replace_missing_reference(&mut state, "old.mp3", "new.mp3"));
    }

    #[test]
    fn relinking_a_real_file_moves_references_and_song_state() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("Starter Music")
            .join("Aurora Drift")
            .join("01 - Glass Horizon.wav");
        let Some(song) = library::read_song(&path, &HashMap::new()) else {
            return;
        };
        let new_key = song.key.clone();
        let old_key = "z:\\gone\\missing.mp3".to_owned();
        let mut state = Persisted::default();
        state.playlists.push(Playlist {
            id: 1,
            name: "Moved".to_owned(),
            songs: vec![old_key.clone(), "keep.mp3".to_owned()],
            created: 1,
            updated: 1,
        });
        state.queues.push(Queue {
            id: 2,
            name: "Evening".to_owned(),
            songs: vec![old_key.clone(), "keep.mp3".to_owned()],
            index: 1,
            position: 4.0,
            updated: 1,
        });
        state.songs.insert(
            old_key.clone(),
            SongExtra {
                favorite: true,
                play_count: 5,
                ..SongExtra::default()
            },
        );
        let mut songs = Vec::new();
        let mut current = Some(old_key.clone());
        let mut selected = HashSet::from([old_key.clone()]);
        apply_relink(
            &mut state,
            &mut songs,
            &mut current,
            &mut selected,
            &old_key,
            song,
        );
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0].key, new_key);
        assert_eq!(
            state.playlists[0].songs,
            vec![new_key.clone(), "keep.mp3".to_owned()]
        );
        assert_eq!(
            state.queues[0].songs,
            vec![new_key.clone(), "keep.mp3".to_owned()]
        );
        assert_eq!(state.queues[0].index, 1);
        assert!(state
            .songs
            .get(&new_key)
            .map(|extra| extra.favorite)
            .unwrap_or(false));
        assert!(!state.songs.contains_key(&old_key));
        assert_eq!(current.as_deref(), Some(new_key.as_str()));
        assert!(selected.contains(&new_key));
    }
}
