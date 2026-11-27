//! Windows notification-area icon, tray menu, system-wide hotkeys and SMTC.
//!
//! The tray and hotkey crates own hidden message windows. Both are created on
//! the same thread as the winit event loop, and their handlers only enqueue an
//! action and wake egui; every playback change still happens in `LiltApp`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesktopAction {
    Show,
    Play,
    Pause,
    TogglePlay,
    Previous,
    Next,
    VolumeUp,
    VolumeDown,
    ToggleDesktopLyrics,
    ToggleLyricsLock,
    ToggleMiniPlayer,
    Quit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompanionWindowKind {
    Lyrics,
    Mini,
    Unlock,
}

/// Logical height of the desktop-lyrics design. The UI and the native rounded
/// window region share this value so their corners and resize border stay aligned.
pub const LYRICS_DESIGN_HEIGHT: f32 = 190.0;

/// Metadata and timeline for the Windows system media flyout.
#[derive(Clone, Debug, Default)]
pub struct MediaInfo {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub position: f64,
    pub duration: f64,
    pub shuffle: bool,
    pub repeat: crate::model::RepeatMode,
}

#[cfg(target_os = "windows")]
mod platform {
    use super::{CompanionWindowKind, DesktopAction, MediaInfo, LYRICS_DESIGN_HEIGHT};
    use crate::icon;
    use crate::model::{Language, RepeatMode};
    use eframe::egui;
    use global_hotkey::{
        hotkey::{Code, HotKey, Modifiers},
        GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    };
    use std::ffi::c_void;
    use std::fs::OpenOptions;
    use std::io::Write;
    use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};
    use tray_icon::{
        menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
        MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };
    use windows::core::HSTRING;
    use windows::Foundation::{TimeSpan, TypedEventHandler};
    use windows::Media::{
        MediaPlaybackAutoRepeatMode, MediaPlaybackStatus, MediaPlaybackType,
        SystemMediaTransportControls, SystemMediaTransportControlsButton,
        SystemMediaTransportControlsButtonPressedEventArgs,
        SystemMediaTransportControlsTimelineProperties,
    };
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::WinRT::{
        ISystemMediaTransportControlsInterop, RoInitialize, RO_INIT_MULTITHREADED,
    };

    const MENU_SHOW: &str = "show";
    const MENU_PLAY_PAUSE: &str = "play_pause";
    const MENU_PREVIOUS: &str = "previous";
    const MENU_NEXT: &str = "next";
    const MENU_DESKTOP_LYRICS: &str = "desktop_lyrics";
    const MENU_LYRICS_LOCK: &str = "lyrics_lock";
    const MENU_MINI_PLAYER: &str = "mini_player";
    const MENU_QUIT: &str = "quit";

    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_LAYERED: i32 = 0x0008_0000;
    const LWA_COLORKEY: u32 = 0x0000_0001;
    const LWA_ALPHA: u32 = 0x0000_0002;
    const LYRICS_ALPHA: u8 = 215;

    type ActionQueue = Arc<Mutex<Vec<DesktopAction>>>;

    #[repr(C)]
    struct WinRect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct WinPoint {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct MinMaxInfo {
        reserved: WinPoint,
        max_size: WinPoint,
        max_position: WinPoint,
        min_track: WinPoint,
        max_track: WinPoint,
    }

    static LYRICS_LAYER_HWND: AtomicIsize = AtomicIsize::new(0);
    static LYRICS_LAYER_SIZE: AtomicU64 = AtomicU64::new(0);
    static LYRICS_SUBCLASS_HWND: AtomicIsize = AtomicIsize::new(0);
    static LYRICS_ORIGINAL_PROC: AtomicIsize = AtomicIsize::new(0);
    static LYRICS_CLICK_THROUGH: AtomicBool = AtomicBool::new(false);
    static LYRICS_WINDOW: AtomicIsize = AtomicIsize::new(0);
    static MINI_LAYER_HWND: AtomicIsize = AtomicIsize::new(0);
    static MINI_LAYER_SIZE: AtomicU64 = AtomicU64::new(0);
    static MINI_WINDOW: AtomicIsize = AtomicIsize::new(0);
    static UNLOCK_WINDOW: AtomicIsize = AtomicIsize::new(0);

    pub struct DesktopIntegration {
        tray: TrayIcon,
        show_item: MenuItem,
        play_pause_item: MenuItem,
        previous_item: MenuItem,
        next_item: MenuItem,
        desktop_lyrics_item: MenuItem,
        lyrics_lock_item: MenuItem,
        mini_player_item: MenuItem,
        quit_item: MenuItem,
        actions: ActionQueue,
        ctx: egui::Context,
        main_window: Arc<AtomicIsize>,
        hidden: Arc<AtomicBool>,
        heartbeat: Arc<AtomicBool>,
        stop: Arc<AtomicBool>,
        heartbeat_thread: Option<JoinHandle<()>>,
        manager: Option<GlobalHotKeyManager>,
        hotkeys: Vec<HotKey>,
        hotkeys_active: bool,
        hotkey_error: Option<String>,
        media: Option<MediaControl>,
        media_error: Option<String>,
        media_attempted: bool,
        labels: Option<(Language, bool, bool, bool, bool)>,
        tooltip: String,
        tray_ready: bool,
    }

    struct MediaControl {
        controls: SystemMediaTransportControls,
        button_token: i64,
        last_title: String,
        last_artist: String,
        last_album: String,
        last_status: Option<MediaPlaybackStatus>,
        last_shuffle: Option<bool>,
        last_repeat: Option<RepeatMode>,
        last_duration: f64,
        last_position: f64,
        last_timeline: Instant,
    }

    impl DesktopIntegration {
        pub fn new(
            ctx: &egui::Context,
            language: Language,
            hotkeys_enabled: bool,
        ) -> Result<Self, String> {
            let actions: ActionQueue = Arc::new(Mutex::new(Vec::new()));
            let main_window = Arc::new(AtomicIsize::new(0));

            let menu = Menu::new();
            let show_item = MenuItem::with_id(
                MENU_SHOW,
                label(language, "Show Lilt", "显示 Lilt"),
                true,
                None,
            );
            let play_pause_item =
                MenuItem::with_id(MENU_PLAY_PAUSE, label(language, "Play", "播放"), true, None);
            let previous_item = MenuItem::with_id(
                MENU_PREVIOUS,
                label(language, "Previous", "上一首"),
                true,
                None,
            );
            let next_item =
                MenuItem::with_id(MENU_NEXT, label(language, "Next", "下一首"), true, None);
            let desktop_lyrics_item = MenuItem::with_id(
                MENU_DESKTOP_LYRICS,
                label(language, "Desktop lyrics", "桌面歌词"),
                true,
                None,
            );
            let lyrics_lock_item = MenuItem::with_id(
                MENU_LYRICS_LOCK,
                label(language, "Lock desktop lyrics", "锁定桌面歌词"),
                true,
                None,
            );
            let mini_player_item = MenuItem::with_id(
                MENU_MINI_PLAYER,
                label(language, "Mini player", "迷你播放器"),
                true,
                None,
            );
            let quit_item = MenuItem::with_id(
                MENU_QUIT,
                label(language, "Quit Lilt", "退出 Lilt"),
                true,
                None,
            );
            let separator = PredefinedMenuItem::separator();
            menu.append_items(&[
                &show_item,
                &play_pause_item,
                &previous_item,
                &next_item,
                &separator,
                &desktop_lyrics_item,
                &lyrics_lock_item,
                &mini_player_item,
                &separator,
                &quit_item,
            ])
            .map_err(|error| format!("tray menu: {error}"))?;

            let tray_icon =
                tray_icon::Icon::from_rgba(icon::app_icon_rgba(), icon::ICON_SIZE, icon::ICON_SIZE)
                    .map_err(|error| format!("tray icon pixels: {error}"))?;
            let tray = TrayIconBuilder::new()
                .with_tooltip("Lilt")
                .with_icon(tray_icon)
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .build()
                .map_err(|error| format!("tray icon: {error}"))?;

            // Install the global handlers only after the tray exists, so a failed
            // build can be retried with a fresh action queue.
            let menu_queue = actions.clone();
            let menu_ctx = ctx.clone();
            let menu_window = main_window.clone();
            MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
                let action = menu_action(event.id.0.as_str());
                if let Some(action) = action {
                    log_line(&format!("tray menu {action:?}"));
                    push_action(&menu_queue, action);
                    wake(&menu_ctx, &menu_window);
                }
            }));

            let click_queue = actions.clone();
            let click_ctx = ctx.clone();
            let click_window = main_window.clone();
            TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = event
                {
                    log_line("tray click Show");
                    push_action(&click_queue, DesktopAction::Show);
                    wake(&click_ctx, &click_window);
                }
            }));

            install_hotkey_handler(ctx, &actions, &main_window);
            let tray_ready = tray.rect().is_some();
            if !tray_ready {
                log_line("tray icon not registered yet");
            }

            let hidden = Arc::new(AtomicBool::new(false));
            let heartbeat = Arc::new(AtomicBool::new(false));
            let stop = Arc::new(AtomicBool::new(false));
            let heartbeat_thread = {
                let window = main_window.clone();
                let hidden = hidden.clone();
                let heartbeat = heartbeat.clone();
                let stop = stop.clone();
                thread::spawn(move || {
                    while !stop.load(Ordering::Relaxed) {
                        if hidden.load(Ordering::Relaxed) && heartbeat.load(Ordering::Relaxed) {
                            let hwnd = window.load(Ordering::Relaxed);
                            if hwnd != 0 {
                                // SAFETY: PostMessage only needs the handle to
                                // stay valid for the duration of the call; a
                                // destroyed window makes it return an error.
                                unsafe {
                                    PostMessageW(hwnd as *mut c_void, WM_PAINT, 0, 0);
                                }
                            }
                        }
                        thread::sleep(Duration::from_millis(100));
                    }
                })
            };

            let mut integration = Self {
                tray,
                show_item,
                play_pause_item,
                previous_item,
                next_item,
                desktop_lyrics_item,
                lyrics_lock_item,
                mini_player_item,
                quit_item,
                actions,
                ctx: ctx.clone(),
                main_window,
                hidden,
                heartbeat,
                stop,
                heartbeat_thread: Some(heartbeat_thread),
                manager: None,
                hotkeys: Vec::new(),
                hotkeys_active: false,
                hotkey_error: None,
                media: None,
                media_error: None,
                media_attempted: false,
                labels: None,
                tooltip: String::new(),
                tray_ready,
            };
            integration.set_hotkeys_enabled(hotkeys_enabled);
            log_line("tray ready");
            Ok(integration)
        }

        /// Register or release the shortcuts. Safe to call every frame.
        pub fn set_hotkeys_enabled(&mut self, enabled: bool) {
            if enabled == self.hotkeys_active {
                return;
            }
            if enabled {
                if self.manager.is_none() {
                    match GlobalHotKeyManager::new() {
                        Ok(manager) => self.manager = Some(manager),
                        Err(error) => {
                            self.hotkey_error = Some(format!("hotkeys: {error}"));
                            log_line("hotkeys unavailable");
                            return;
                        }
                    }
                }
                let Some(manager) = &self.manager else {
                    return;
                };
                self.hotkeys.clear();
                let mut failures = Vec::new();
                for (hotkey, action) in hotkey_definitions() {
                    match manager.register(hotkey) {
                        Ok(()) => self.hotkeys.push(hotkey),
                        Err(error) => failures.push(format!("{}: {error}", hotkey_name(action))),
                    }
                }
                self.hotkeys_active = true;
                self.hotkey_error = if failures.is_empty() {
                    None
                } else {
                    log_line(&format!("hotkey failures: {}", failures.join("; ")));
                    Some(failures.join("; "))
                };
                log_line(&format!("hotkeys registered: {}", self.hotkeys.len()));
            } else {
                if let Some(manager) = &self.manager {
                    for hotkey in &self.hotkeys {
                        let _ = manager.unregister(*hotkey);
                    }
                }
                self.hotkeys.clear();
                self.hotkeys_active = false;
                self.hotkey_error = None;
                log_line("hotkeys released");
            }
        }

        pub fn hotkey_error(&self) -> Option<&str> {
            self.hotkey_error.as_deref()
        }

        pub fn media_error(&self) -> Option<&str> {
            self.media_error.as_deref()
        }

        /// Close-to-tray stays disabled until the shell actually shows the icon.
        pub fn tray_ready(&self) -> bool {
            self.tray_ready
        }

        /// Called once per frame with the root window handle. Hidden windows do
        /// not receive scheduled redraws on Windows, so native callbacks post a
        /// paint message here to run the queued action.
        pub fn set_main_window(&mut self, hwnd: isize) {
            if self.main_window.swap(hwnd, Ordering::Relaxed) != hwnd {
                log_line(&format!("main window handle {hwnd}"));
            }
            if !self.media_attempted && hwnd != 0 {
                self.media_attempted = true;
                match MediaControl::new(
                    hwnd,
                    self.ctx.clone(),
                    self.actions.clone(),
                    self.main_window.clone(),
                ) {
                    Ok(media) => {
                        log_line("SMTC enabled");
                        self.media = Some(media);
                        self.media_error = None;
                    }
                    Err(error) => {
                        log_line(&format!("SMTC unavailable: {error}"));
                        self.media_error = Some(error);
                    }
                }
            }
        }

        pub fn set_hidden(&self, hidden: bool) {
            self.hidden.store(hidden, Ordering::Relaxed);
        }

        /// Keep a low-rate paint heartbeat while the hidden app still needs
        /// update ticks (playback, scan progress, sleep timer or a pending save).
        pub fn set_heartbeat(&self, active: bool) {
            self.heartbeat.store(active, Ordering::Relaxed);
        }

        pub fn pending_actions(&self) -> usize {
            self.actions
                .lock()
                .map(|guard| guard.len())
                .unwrap_or_default()
        }

        pub fn poll_actions(&mut self) -> Vec<DesktopAction> {
            let mut guard = self
                .actions
                .lock()
                .unwrap_or_else(|poison| poison.into_inner());
            std::mem::take(&mut *guard)
        }

        /// Keep the menu wording and tooltip in step with playback and language.
        pub fn sync(
            &mut self,
            language: Language,
            playing: bool,
            track: Option<&str>,
            desktop_lyrics: bool,
            lyrics_locked: bool,
            mini_player: bool,
        ) {
            if !self.tray_ready && self.tray.rect().is_some() {
                self.tray_ready = true;
                log_line("tray icon registered");
            }
            let labels = (
                language,
                playing,
                desktop_lyrics,
                lyrics_locked,
                mini_player,
            );
            if self.labels != Some(labels) {
                self.show_item
                    .set_text(label(language, "Show Lilt", "显示 Lilt"));
                self.play_pause_item.set_text(if playing {
                    label(language, "Pause", "暂停")
                } else {
                    label(language, "Play", "播放")
                });
                self.previous_item
                    .set_text(label(language, "Previous", "上一首"));
                self.next_item.set_text(label(language, "Next", "下一首"));
                self.desktop_lyrics_item.set_text(if desktop_lyrics {
                    label(language, "Hide desktop lyrics", "隐藏桌面歌词")
                } else {
                    label(language, "Desktop lyrics", "显示桌面歌词")
                });
                self.lyrics_lock_item.set_text(if lyrics_locked {
                    label(language, "Unlock desktop lyrics", "解锁桌面歌词")
                } else {
                    label(language, "Lock desktop lyrics", "锁定桌面歌词")
                });
                self.mini_player_item.set_text(if mini_player {
                    label(language, "Hide mini player", "隐藏迷你播放器")
                } else {
                    label(language, "Mini player", "显示迷你播放器")
                });
                self.quit_item
                    .set_text(label(language, "Quit Lilt", "退出 Lilt"));
                self.labels = Some(labels);
            }
            let mut tooltip = String::from("Lilt");
            if let Some(track) = track {
                let trimmed: String = track.chars().take(96).collect();
                tooltip.push_str(" — ");
                tooltip.push_str(trimmed.trim());
            }
            if tooltip != self.tooltip {
                let _ = self.tray.set_tooltip(Some(&tooltip));
                self.tooltip = tooltip;
            }
        }

        pub fn sync_media(&mut self, info: &MediaInfo) {
            let Some(media) = &mut self.media else {
                return;
            };
            if let Err(error) = media.sync(info) {
                log_line(&format!("SMTC sync error: {error}"));
            }
        }
    }

    impl Drop for DesktopIntegration {
        fn drop(&mut self) {
            self.heartbeat.store(false, Ordering::Relaxed);
            self.stop.store(true, Ordering::Relaxed);
            if let Some(thread) = self.heartbeat_thread.take() {
                let _ = thread.join();
            }
            if let Some(manager) = &self.manager {
                for hotkey in &self.hotkeys {
                    let _ = manager.unregister(*hotkey);
                }
            }
            if let Some(media) = &self.media {
                let _ = media.controls.SetIsEnabled(false);
                let _ = media.controls.RemoveButtonPressed(media.button_token);
            }
            let _ = self.tray.set_visible(false);
            log_line("tray removed");
        }
    }

    impl MediaControl {
        fn new(
            hwnd: isize,
            ctx: egui::Context,
            actions: ActionQueue,
            main_window: Arc<AtomicIsize>,
        ) -> Result<Self, String> {
            // winit has usually initialized COM for its windows. RoInitialize
            // returns RPC_E_CHANGED_MODE when that was an STA; the later WinRT
            // calls still work in that case.
            unsafe {
                let _ = RoInitialize(RO_INIT_MULTITHREADED);
            }
            let interop: ISystemMediaTransportControlsInterop = windows::core::factory::<
                SystemMediaTransportControls,
                ISystemMediaTransportControlsInterop,
            >()
            .map_err(|error| format!("SMTC factory: {error}"))?;
            let controls: SystemMediaTransportControls =
                unsafe { interop.GetForWindow(HWND(hwnd as *mut c_void)) }
                    .map_err(|error| format!("SMTC window: {error}"))?;
            controls
                .SetIsEnabled(true)
                .map_err(|error| format!("SMTC enable: {error}"))?;
            for result in [
                controls.SetIsPlayEnabled(true),
                controls.SetIsPauseEnabled(true),
                controls.SetIsStopEnabled(false),
                controls.SetIsNextEnabled(true),
                controls.SetIsPreviousEnabled(true),
                controls.SetIsFastForwardEnabled(false),
                controls.SetIsRewindEnabled(false),
            ] {
                result.map_err(|error| format!("SMTC buttons: {error}"))?;
            }
            if let Ok(updater) = controls.DisplayUpdater() {
                let _ = updater.SetType(MediaPlaybackType::Music);
                let _ = updater.SetAppMediaId(&HSTRING::from("Lilt"));
                let _ = updater.Update();
            }

            let queue = actions.clone();
            let window = main_window.clone();
            let ctx = ctx.clone();
            let handler = TypedEventHandler::<
                SystemMediaTransportControls,
                SystemMediaTransportControlsButtonPressedEventArgs,
            >::new(move |_sender, args| {
                let action = match args.as_ref().and_then(|args| args.Button().ok()) {
                    Some(button) if button == SystemMediaTransportControlsButton::Play => {
                        Some(DesktopAction::Play)
                    }
                    Some(button) if button == SystemMediaTransportControlsButton::Pause => {
                        Some(DesktopAction::Pause)
                    }
                    Some(button) if button == SystemMediaTransportControlsButton::Stop => {
                        Some(DesktopAction::Pause)
                    }
                    Some(button) if button == SystemMediaTransportControlsButton::Next => {
                        Some(DesktopAction::Next)
                    }
                    Some(button) if button == SystemMediaTransportControlsButton::Previous => {
                        Some(DesktopAction::Previous)
                    }
                    _ => None,
                };
                if let Some(action) = action {
                    log_line(&format!("SMTC button {action:?}"));
                    push_action(&queue, action);
                    wake(&ctx, &window);
                }
                Ok(())
            });
            let button_token = controls
                .ButtonPressed(&handler)
                .map_err(|error| format!("SMTC handler: {error}"))?;

            Ok(Self {
                controls,
                button_token,
                last_title: String::new(),
                last_artist: String::new(),
                last_album: String::new(),
                last_status: None,
                last_shuffle: None,
                last_repeat: None,
                last_duration: -1.0,
                last_position: -1.0,
                last_timeline: Instant::now() - Duration::from_secs(5),
            })
        }

        fn sync(&mut self, info: &MediaInfo) -> windows::core::Result<()> {
            let has_track = !info.title.is_empty();
            let title = if has_track {
                info.title.clone()
            } else {
                "Lilt".to_owned()
            };
            let artist = if info.artist.is_empty() {
                "Lilt".to_owned()
            } else {
                info.artist.clone()
            };
            let album = info.album.clone();
            let metadata_changed =
                self.last_title != title || self.last_artist != artist || self.last_album != album;
            if metadata_changed {
                let updater = self.controls.DisplayUpdater()?;
                if has_track {
                    updater.SetType(MediaPlaybackType::Music)?;
                    updater.SetAppMediaId(&HSTRING::from("Lilt"))?;
                    let music = updater.MusicProperties()?;
                    music.SetTitle(&HSTRING::from(title.as_str()))?;
                    music.SetArtist(&HSTRING::from(artist.as_str()))?;
                    if !album.is_empty() {
                        let _ = music.SetAlbumTitle(&HSTRING::from(album.as_str()));
                    }
                    updater.Update()?;
                } else {
                    updater.ClearAll()?;
                    updater.Update()?;
                }
                self.last_title = title;
                self.last_artist = artist;
                self.last_album = album;
            }

            let status = if !has_track {
                MediaPlaybackStatus::Stopped
            } else if info.playing {
                MediaPlaybackStatus::Playing
            } else {
                MediaPlaybackStatus::Paused
            };
            if self.last_status != Some(status) {
                self.controls.SetPlaybackStatus(status)?;
                self.last_status = Some(status);
            }

            if self.last_shuffle != Some(info.shuffle) {
                let _ = self.controls.SetShuffleEnabled(info.shuffle);
                self.last_shuffle = Some(info.shuffle);
            }
            if self.last_repeat != Some(info.repeat) {
                let repeat = match info.repeat {
                    RepeatMode::Off => MediaPlaybackAutoRepeatMode::None,
                    RepeatMode::All => MediaPlaybackAutoRepeatMode::List,
                    RepeatMode::One => MediaPlaybackAutoRepeatMode::Track,
                };
                let _ = self.controls.SetAutoRepeatMode(repeat);
                self.last_repeat = Some(info.repeat);
            }

            let duration = info.duration.max(0.0);
            let position = info.position.clamp(0.0, duration);
            let timeline_due = metadata_changed
                || Instant::now().duration_since(self.last_timeline) > Duration::from_millis(900)
                || (duration - self.last_duration).abs() > 0.2
                || (position - self.last_position).abs() > 1.0;
            if timeline_due {
                let timeline = SystemMediaTransportControlsTimelineProperties::new()?;
                let end = TimeSpan {
                    Duration: seconds_to_ticks(duration),
                };
                timeline.SetStartTime(TimeSpan { Duration: 0 })?;
                timeline.SetMinSeekTime(TimeSpan { Duration: 0 })?;
                timeline.SetMaxSeekTime(end)?;
                timeline.SetEndTime(end)?;
                timeline.SetPosition(TimeSpan {
                    Duration: seconds_to_ticks(position),
                })?;
                self.controls.UpdateTimelineProperties(&timeline)?;
                self.last_duration = duration;
                self.last_position = position;
                self.last_timeline = Instant::now();
            }
            Ok(())
        }
    }

    fn seconds_to_ticks(seconds: f64) -> i64 {
        (seconds.max(0.0) * 10_000_000.0).round() as i64
    }

    fn menu_action(id: &str) -> Option<DesktopAction> {
        match id {
            MENU_SHOW => Some(DesktopAction::Show),
            MENU_PLAY_PAUSE => Some(DesktopAction::TogglePlay),
            MENU_PREVIOUS => Some(DesktopAction::Previous),
            MENU_NEXT => Some(DesktopAction::Next),
            MENU_DESKTOP_LYRICS => Some(DesktopAction::ToggleDesktopLyrics),
            MENU_LYRICS_LOCK => Some(DesktopAction::ToggleLyricsLock),
            MENU_MINI_PLAYER => Some(DesktopAction::ToggleMiniPlayer),
            MENU_QUIT => Some(DesktopAction::Quit),
            _ => None,
        }
    }

    fn label(language: Language, en: &'static str, zh: &'static str) -> &'static str {
        if language == Language::Zh {
            zh
        } else {
            en
        }
    }

    struct WindowTitleFinder {
        target: Vec<u16>,
        pid: u32,
        found: *mut c_void,
    }

    unsafe extern "system" fn find_window_title(hwnd: *mut c_void, lparam: isize) -> i32 {
        let finder = &mut *(lparam as *mut WindowTitleFinder);
        let mut window_pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut window_pid);
        if window_pid != finder.pid {
            return 1;
        }
        let mut buffer = [0u16; 256];
        let length = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32);
        if length > 0 && buffer[..length as usize] == finder.target[..] {
            finder.found = hwnd;
            return 0;
        }
        1
    }

    fn find_window_by_title(title: &str, cached: &AtomicIsize) -> *mut c_void {
        let known = cached.load(Ordering::Relaxed);
        if known != 0 && unsafe { IsWindow(known as *mut c_void) } != 0 {
            let mut window_pid = 0u32;
            unsafe { GetWindowThreadProcessId(known as *mut c_void, &mut window_pid) };
            if window_pid == std::process::id() {
                return known as *mut c_void;
            }
        }
        let mut finder = WindowTitleFinder {
            target: title.encode_utf16().collect(),
            pid: std::process::id(),
            found: std::ptr::null_mut(),
        };
        unsafe {
            EnumWindows(
                find_window_title,
                &mut finder as *mut WindowTitleFinder as isize,
            );
        }
        cached.store(finder.found as isize, Ordering::Relaxed);
        finder.found
    }

    /// Whether the system pointer currently sits inside a companion window.
    /// The locked lyrics overlay is click-through, so egui gets no hover input
    /// from it and the unlock pill has to poll the OS cursor instead. Returns
    /// `None` on platforms without this check so callers keep the previous
    /// always-visible behaviour.
    pub fn cursor_inside_window(title: &str, kind: CompanionWindowKind) -> Option<bool> {
        let cached = match kind {
            CompanionWindowKind::Lyrics => &LYRICS_WINDOW,
            CompanionWindowKind::Mini => &MINI_WINDOW,
            CompanionWindowKind::Unlock => &UNLOCK_WINDOW,
        };
        let hwnd = find_window_by_title(title, cached);
        if hwnd.is_null() {
            return Some(false);
        }
        let mut rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let mut cursor = WinPoint { x: 0, y: 0 };
        unsafe {
            if GetWindowRect(hwnd, &mut rect) == 0 || GetCursorPos(&mut cursor) == 0 {
                return Some(false);
            }
        }
        let inside = cursor.x >= rect.left
            && cursor.x < rect.right
            && cursor.y >= rect.top
            && cursor.y < rect.bottom;
        Some(inside)
    }

    fn push_action(queue: &ActionQueue, action: DesktopAction) {
        if let Ok(mut guard) = queue.lock() {
            guard.push(action);
        }
    }

    /// Append one line to the optional test hook file. Never creates the file
    /// unless `LILT_DESKTOP_LOG` points at a usable path.
    pub fn log_line(text: &str) {
        let Ok(path) = std::env::var("LILT_DESKTOP_LOG") else {
            return;
        };
        if path.trim().is_empty() {
            return;
        }
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{text}");
        }
    }

    fn install_hotkey_handler(
        ctx: &egui::Context,
        actions: &ActionQueue,
        main_window: &Arc<AtomicIsize>,
    ) {
        let queue = actions.clone();
        let ctx = ctx.clone();
        let window = main_window.clone();
        let map: Vec<(u32, DesktopAction)> = hotkey_definitions()
            .iter()
            .map(|(hotkey, action)| (hotkey.id(), *action))
            .collect();
        GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
            if event.state != HotKeyState::Pressed {
                return;
            }
            if let Some((_, action)) = map.iter().find(|(id, _)| *id == event.id) {
                log_line(&format!("hotkey {action:?}"));
                push_action(&queue, *action);
                wake(&ctx, &window);
            }
        }));
    }

    /// Applies the desktop-lyric appearance: a semi-transparent rounded card
    /// while unlocked and a pure black colour key while locked. The mini
    /// player keeps its own translucent rounded window region.
    pub fn configure_companion_window(
        title: &str,
        kind: CompanionWindowKind,
        click_through: bool,
        scale: f32,
    ) {
        let hwnd = match kind {
            CompanionWindowKind::Lyrics => find_window_by_title(title, &LYRICS_WINDOW),
            CompanionWindowKind::Mini => find_window_by_title(title, &MINI_WINDOW),
            CompanionWindowKind::Unlock => find_window_by_title(title, &UNLOCK_WINDOW),
        };
        if hwnd.is_null() {
            return;
        }
        let lyrics = matches!(kind, CompanionWindowKind::Lyrics);
        let unlock = matches!(kind, CompanionWindowKind::Unlock);
        if lyrics {
            install_lyrics_hit_test(hwnd, click_through);
        }
        if lyrics || unlock {
            let locked = lyrics && click_through;
            unsafe {
                let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
                if ex_style & WS_EX_LAYERED == 0 {
                    SetWindowLongW(hwnd, GWL_EXSTYLE, ex_style | WS_EX_LAYERED);
                }
                if locked || unlock {
                    SetLayeredWindowAttributes(hwnd, 0, 0, LWA_COLORKEY);
                } else {
                    SetLayeredWindowAttributes(hwnd, 0, LYRICS_ALPHA, LWA_ALPHA);
                }
            }
        }
        if unlock {
            return;
        }
        if lyrics {
            if !click_through {
                apply_rounded_region(hwnd, &LYRICS_LAYER_HWND, &LYRICS_LAYER_SIZE, scale);
            }
            return;
        }
        apply_rounded_region(hwnd, &MINI_LAYER_HWND, &MINI_LAYER_SIZE, scale);
    }

    /// Sets a rounded window region once per window size. `SetWindowRgn` takes
    /// ownership of the region, so it is not deleted here.
    fn apply_rounded_region(
        hwnd: *mut c_void,
        last_hwnd: &AtomicIsize,
        last_size: &AtomicU64,
        scale: f32,
    ) {
        let mut rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if unsafe { GetClientRect(hwnd, &mut rect) } == 0 {
            return;
        }
        let width = (rect.right - rect.left).max(1);
        let height = (rect.bottom - rect.top).max(1);
        let size_key = ((width as u64) << 32) | height as u64;
        let hwnd_id = hwnd as isize;
        if last_hwnd.load(Ordering::Relaxed) == hwnd_id
            && last_size.load(Ordering::Relaxed) == size_key
        {
            return;
        }
        last_hwnd.store(hwnd_id, Ordering::Relaxed);
        last_size.store(size_key, Ordering::Relaxed);

        unsafe {
            let dpi = GetDpiForWindow(hwnd).max(96) as f32 / 96.0;
            let scale = scale.max(0.01);
            let margin_x = ((COMPANION_REGION_MARGIN_X * dpi * scale).round().max(0.0) as i32)
                .min((width / 4).max(0));
            let margin_y = ((COMPANION_REGION_MARGIN_Y * dpi * scale).round().max(0.0) as i32)
                .min((height / 4).max(0));
            let radius = (18.0 * dpi * scale)
                .round()
                .min((width.min(height) / 2).max(1) as f32) as i32;
            let right = (width - margin_x + 1).max(margin_x + 1);
            let bottom = (height - margin_y + 1).max(margin_y + 1);
            let region =
                CreateRoundRectRgn(margin_x, margin_y, right, bottom, radius * 2, radius * 2);
            if !region.is_null() {
                SetWindowRgn(hwnd, region, 1);
            }
        }
    }

    /// The widget is always clickable, but a locked lyric window must not
    /// intercept clicks meant for the desktop. `WM_NCHITTEST` is used instead
    /// of `WS_EX_TRANSPARENT` so the layered window's colour-key transparency
    /// keeps working.
    fn install_lyrics_hit_test(hwnd: *mut c_void, click_through: bool) {
        let hwnd_id = hwnd as isize;
        if LYRICS_SUBCLASS_HWND.load(Ordering::Relaxed) != hwnd_id {
            let previous = unsafe {
                SetWindowLongPtrW(hwnd, GWLP_WNDPROC, lyrics_window_proc as usize as isize)
            };
            if previous != 0 {
                LYRICS_ORIGINAL_PROC.store(previous, Ordering::Relaxed);
                LYRICS_SUBCLASS_HWND.store(hwnd_id, Ordering::Relaxed);
            }
        }
        LYRICS_CLICK_THROUGH.store(click_through, Ordering::Relaxed);
    }

    unsafe extern "system" fn lyrics_window_proc(
        hwnd: *mut c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize {
        if message == WM_GETMINMAXINFO {
            // Let the default procedure fill the other fields first; a
            // MINMAXINFO left partly uninitialised can stop the native sizing
            // loop from moving at all.
            DefWindowProcW(hwnd, message, wparam, lparam);
            let info = &mut *(lparam as *mut MinMaxInfo);
            info.min_track = WinPoint { x: 1, y: 1 };
            info.max_track = WinPoint {
                x: 100_000,
                y: 100_000,
            };
            return 0;
        }
        if message == WM_NCHITTEST {
            if LYRICS_CLICK_THROUGH.load(Ordering::Relaxed) {
                return HTTRANSPARENT;
            }
            if let Some(hit) = lyrics_resize_hit(hwnd, lparam) {
                return hit;
            }
        }
        let original = LYRICS_ORIGINAL_PROC.load(Ordering::Relaxed);
        if original != 0 {
            CallWindowProcW(original, hwnd, message, wparam, lparam)
        } else {
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
    }

    /// A frameless winit window draws its client area over the whole window, so
    /// `DefWindowProc` reports `HTCLIENT` even on the frame and Windows never
    /// offers a resize cursor. Supply the missing resize border ourselves while
    /// unlocked. The hit test uses screen coordinates from `WM_NCHITTEST` and a
    /// DPI-scaled eight-point border.
    unsafe fn lyrics_resize_hit(hwnd: *mut c_void, lparam: isize) -> Option<isize> {
        let mut rect = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return None;
        }
        let packed = lparam as i32;
        let x = (packed & 0xffff) as u16 as i16 as i32;
        let y = ((packed >> 16) & 0xffff) as u16 as i16 as i32;
        let mut client = WinRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        if GetClientRect(hwnd, &mut client) == 0 {
            return None;
        }
        let dpi = GetDpiForWindow(hwnd).max(96) as f32 / 96.0;
        let height = (client.bottom - client.top).max(1) as f32 / dpi;
        let scale = (height / LYRICS_DESIGN_HEIGHT).max(0.01);
        // The rounded window region already clips the outer 6/5-point margin,
        // so the resize zone extends past that margin. The band scales with
        // the leaf, with a small physical floor so it stays grabbable.
        let edge = (LYRICS_RESIZE_EDGE * dpi * scale).max(4.0 * dpi);
        let border_x = ((COMPANION_REGION_MARGIN_X * dpi * scale) + edge).round() as i32;
        let border_y = ((COMPANION_REGION_MARGIN_Y * dpi * scale) + edge).round() as i32;
        resize_hit_code(x, y, &rect, border_x, border_y)
    }

    fn resize_hit_code(
        x: i32,
        y: i32,
        rect: &WinRect,
        border_x: i32,
        border_y: i32,
    ) -> Option<isize> {
        if x < rect.left || x >= rect.right || y < rect.top || y >= rect.bottom {
            return None;
        }
        let left = x - rect.left < border_x;
        let right = rect.right - 1 - x < border_x;
        let top = y - rect.top < border_y;
        let bottom = rect.bottom - 1 - y < border_y;
        match (left, right, top, bottom) {
            (true, _, true, _) => Some(HTTOPLEFT),
            (_, true, true, _) => Some(HTTOPRIGHT),
            (true, _, _, true) => Some(HTBOTTOMLEFT),
            (_, true, _, true) => Some(HTBOTTOMRIGHT),
            (true, _, _, _) => Some(HTLEFT),
            (_, true, _, _) => Some(HTRIGHT),
            (_, _, true, _) => Some(HTTOP),
            (_, _, _, true) => Some(HTBOTTOM),
            _ => None,
        }
    }

    /// Wake the root window from the companion viewports or another callback.
    /// A hidden window still receives `WM_PAINT`, which winit turns into an
    /// update even when scheduled repaints are not delivered.
    pub fn wake_main_window(hwnd: isize) {
        if hwnd != 0 {
            // SAFETY: the handle is the live root window reported by eframe;
            // if it has already been destroyed PostMessage simply fails.
            unsafe {
                PostMessageW(hwnd as *mut c_void, WM_PAINT, 0, 0);
            }
        }
    }

    /// Move and resize the root window from the UI thread. The mini player
    /// uses this to grow into the full window; coordinates are egui points and
    /// are scaled to the window's DPI before reaching Win32.
    pub fn set_window_outer_rect(hwnd: isize, x: f32, y: f32, width: f32, height: f32) -> bool {
        if hwnd == 0
            || !x.is_finite()
            || !y.is_finite()
            || !width.is_finite()
            || !height.is_finite()
            || width < 1.0
            || height < 1.0
        {
            return false;
        }
        // SAFETY: the handle is the live root window reported by eframe. If it
        // was destroyed SetWindowPos fails and the caller falls back to a
        // normal show.
        unsafe {
            let dpi = GetDpiForWindow(hwnd as *mut c_void).max(96) as f32 / 96.0;
            SetWindowPos(
                hwnd as *mut c_void,
                std::ptr::null_mut(),
                (x * dpi).round() as i32,
                (y * dpi).round() as i32,
                (width * dpi).round() as i32,
                (height * dpi).round() as i32,
                SWP_NOZORDER | SWP_NOACTIVATE,
            ) != 0
        }
    }

    /// Wake the UI thread even when the root window is hidden. `WM_PAINT` is
    /// delivered directly to the window procedure, and winit turns it into a
    /// `RedrawRequested` event, which is exactly eframe's update path.
    fn wake(ctx: &egui::Context, main_window: &AtomicIsize) {
        ctx.request_repaint();
        wake_main_window(main_window.load(Ordering::Relaxed));
    }

    const WM_PAINT: u32 = 0x000F;
    const WM_GETMINMAXINFO: u32 = 0x0024;
    const WM_NCHITTEST: u32 = 0x0084;
    const GWLP_WNDPROC: i32 = -4;
    const HTTRANSPARENT: isize = -1;
    const HTLEFT: isize = 10;
    const HTRIGHT: isize = 11;
    const HTTOP: isize = 12;
    const HTTOPLEFT: isize = 13;
    const HTTOPRIGHT: isize = 14;
    const HTBOTTOM: isize = 15;
    const HTBOTTOMLEFT: isize = 16;
    const HTBOTTOMRIGHT: isize = 17;
    const COMPANION_REGION_MARGIN_X: f32 = 6.0;
    const COMPANION_REGION_MARGIN_Y: f32 = 5.0;
    const LYRICS_RESIZE_EDGE: f32 = 8.0;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;

    #[link(name = "user32")]
    extern "system" {
        fn PostMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> i32;
        fn SetWindowPos(
            hwnd: *mut c_void,
            insert_after: *mut c_void,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            flags: u32,
        ) -> i32;
        fn EnumWindows(
            callback: unsafe extern "system" fn(*mut c_void, isize) -> i32,
            lparam: isize,
        ) -> i32;
        fn GetWindowTextW(hwnd: *mut c_void, text: *mut u16, max: i32) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
        fn IsWindow(hwnd: *mut c_void) -> i32;
        fn GetWindowLongW(hwnd: *mut c_void, index: i32) -> i32;
        fn SetWindowLongW(hwnd: *mut c_void, index: i32, value: i32) -> i32;
        fn SetLayeredWindowAttributes(
            hwnd: *mut c_void,
            color_key: u32,
            alpha: u8,
            flags: u32,
        ) -> i32;
        fn SetWindowLongPtrW(hwnd: *mut c_void, index: i32, value: isize) -> isize;
        fn CallWindowProcW(
            previous: isize,
            hwnd: *mut c_void,
            msg: u32,
            wparam: usize,
            lparam: isize,
        ) -> isize;
        fn DefWindowProcW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn GetClientRect(hwnd: *mut c_void, rect: *mut WinRect) -> i32;
        fn GetWindowRect(hwnd: *mut c_void, rect: *mut WinRect) -> i32;
        fn GetCursorPos(point: *mut WinPoint) -> i32;
        fn CreateRoundRectRgn(
            left: i32,
            top: i32,
            right: i32,
            bottom: i32,
            width: i32,
            height: i32,
        ) -> *mut c_void;
        fn SetWindowRgn(hwnd: *mut c_void, region: *mut c_void, redraw: i32) -> i32;
        fn GetDpiForWindow(hwnd: *mut c_void) -> u32;
    }

    fn modifiers() -> Modifiers {
        Modifiers::CONTROL | Modifiers::ALT
    }

    fn hotkey_definitions() -> [(HotKey, DesktopAction); 6] {
        [
            (
                HotKey::new(Some(modifiers()), Code::Space),
                DesktopAction::TogglePlay,
            ),
            (
                HotKey::new(Some(modifiers()), Code::ArrowLeft),
                DesktopAction::Previous,
            ),
            (
                HotKey::new(Some(modifiers()), Code::ArrowRight),
                DesktopAction::Next,
            ),
            (
                HotKey::new(Some(modifiers()), Code::ArrowUp),
                DesktopAction::VolumeUp,
            ),
            (
                HotKey::new(Some(modifiers()), Code::ArrowDown),
                DesktopAction::VolumeDown,
            ),
            (
                HotKey::new(Some(modifiers()), Code::KeyL),
                DesktopAction::ToggleDesktopLyrics,
            ),
        ]
    }

    fn hotkey_name(action: DesktopAction) -> &'static str {
        match action {
            DesktopAction::TogglePlay => "Ctrl+Alt+Space",
            DesktopAction::Previous => "Ctrl+Alt+Left",
            DesktopAction::Next => "Ctrl+Alt+Right",
            DesktopAction::VolumeUp => "Ctrl+Alt+Up",
            DesktopAction::VolumeDown => "Ctrl+Alt+Down",
            DesktopAction::ToggleDesktopLyrics => "Ctrl+Alt+L",
            DesktopAction::Show
            | DesktopAction::Play
            | DesktopAction::Pause
            | DesktopAction::ToggleLyricsLock
            | DesktopAction::ToggleMiniPlayer
            | DesktopAction::Quit => "tray",
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn resize_hit_test_matches_the_visible_border() {
            let rect = WinRect {
                left: 100,
                top: 200,
                right: 1000,
                bottom: 390,
            };
            assert_eq!(resize_hit_code(110, 300, &rect, 14, 13), Some(HTLEFT));
            assert_eq!(resize_hit_code(985, 300, &rect, 14, 13), None);
            assert_eq!(resize_hit_code(990, 300, &rect, 14, 13), Some(HTRIGHT));
            assert_eq!(resize_hit_code(500, 210, &rect, 14, 13), Some(HTTOP));
            assert_eq!(resize_hit_code(500, 382, &rect, 14, 13), Some(HTBOTTOM));
            assert_eq!(resize_hit_code(110, 210, &rect, 14, 13), Some(HTTOPLEFT));
            assert_eq!(resize_hit_code(990, 210, &rect, 14, 13), Some(HTTOPRIGHT));
            assert_eq!(resize_hit_code(110, 382, &rect, 14, 13), Some(HTBOTTOMLEFT));
            assert_eq!(
                resize_hit_code(990, 382, &rect, 14, 13),
                Some(HTBOTTOMRIGHT)
            );
            assert_eq!(resize_hit_code(500, 300, &rect, 14, 13), None);
            assert_eq!(resize_hit_code(99, 300, &rect, 14, 13), None);
            assert_eq!(resize_hit_code(1000, 300, &rect, 14, 13), None);
        }

        #[test]
        fn tray_menu_ids_map_to_actions() {
            assert_eq!(menu_action(MENU_SHOW), Some(DesktopAction::Show));
            assert_eq!(
                menu_action(MENU_PLAY_PAUSE),
                Some(DesktopAction::TogglePlay)
            );
            assert_eq!(menu_action(MENU_PREVIOUS), Some(DesktopAction::Previous));
            assert_eq!(menu_action(MENU_NEXT), Some(DesktopAction::Next));
            assert_eq!(
                menu_action(MENU_DESKTOP_LYRICS),
                Some(DesktopAction::ToggleDesktopLyrics)
            );
            assert_eq!(
                menu_action(MENU_LYRICS_LOCK),
                Some(DesktopAction::ToggleLyricsLock)
            );
            assert_eq!(
                menu_action(MENU_MINI_PLAYER),
                Some(DesktopAction::ToggleMiniPlayer)
            );
            assert_eq!(menu_action(MENU_QUIT), Some(DesktopAction::Quit));
            assert_eq!(menu_action("unknown"), None);
        }

        #[test]
        fn six_shortcuts_have_unique_ids() {
            let definitions = hotkey_definitions();
            assert_eq!(definitions.len(), 6);
            let mut ids: Vec<u32> = definitions.iter().map(|(hotkey, _)| hotkey.id()).collect();
            ids.sort_unstable();
            ids.dedup();
            assert_eq!(ids.len(), 6);
            assert_eq!(hotkey_name(DesktopAction::TogglePlay), "Ctrl+Alt+Space");
            assert_eq!(
                hotkey_name(DesktopAction::ToggleDesktopLyrics),
                "Ctrl+Alt+L"
            );
        }

        #[test]
        fn media_timeline_uses_100ns_ticks() {
            assert_eq!(seconds_to_ticks(0.0), 0);
            assert_eq!(seconds_to_ticks(1.5), 15_000_000);
            assert_eq!(seconds_to_ticks(-3.0), 0);
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use super::{CompanionWindowKind, DesktopAction};
    use crate::model::Language;
    use eframe::egui;

    /// The desktop target of this build is Windows. Other platforms still
    /// compile with the same API, without a tray icon or global shortcuts.
    pub struct DesktopIntegration;

    impl DesktopIntegration {
        pub fn new(
            _ctx: &egui::Context,
            _language: Language,
            _hotkeys_enabled: bool,
        ) -> Result<Self, String> {
            Err("tray integration is built for Windows only".to_owned())
        }

        pub fn set_hotkeys_enabled(&mut self, _enabled: bool) {}

        pub fn set_main_window(&mut self, _hwnd: isize) {}

        pub fn set_hidden(&self, _hidden: bool) {}

        pub fn set_heartbeat(&self, _active: bool) {}

        pub fn hotkey_error(&self) -> Option<&str> {
            None
        }

        pub fn media_error(&self) -> Option<&str> {
            None
        }

        pub fn tray_ready(&self) -> bool {
            false
        }

        pub fn pending_actions(&self) -> usize {
            0
        }

        pub fn poll_actions(&mut self) -> Vec<DesktopAction> {
            Vec::new()
        }

        pub fn sync(
            &mut self,
            _language: Language,
            _playing: bool,
            _track: Option<&str>,
            _desktop_lyrics: bool,
            _lyrics_locked: bool,
            _mini_player: bool,
        ) {
        }

        pub fn sync_media(&mut self, _info: &super::MediaInfo) {}
    }

    pub fn log_line(_text: &str) {}

    pub fn cursor_inside_window(_title: &str, _kind: CompanionWindowKind) -> Option<bool> {
        None
    }

    pub fn wake_main_window(_hwnd: isize) {}

    pub fn set_window_outer_rect(
        _hwnd: isize,
        _x: f32,
        _y: f32,
        _width: f32,
        _height: f32,
    ) -> bool {
        false
    }

    pub fn configure_companion_window(
        _title: &str,
        _kind: CompanionWindowKind,
        _click_through: bool,
        _scale: f32,
    ) {
    }
}

pub use platform::*;

/// Wake the root window from companion viewports on any platform.
pub fn wake_main_window(hwnd: isize) {
    platform::wake_main_window(hwnd);
}

/// Move and resize the root window in egui points. Returns false when the
/// platform cannot apply the geometry, so callers can skip the animation.
pub fn set_window_outer_rect(hwnd: isize, x: f32, y: f32, width: f32, height: f32) -> bool {
    platform::set_window_outer_rect(hwnd, x, y, width, height)
}

/// Apply the native rounded shape and, for the lyric window, the click-through
/// state used by the companion windows.
pub fn configure_companion_window(
    title: &str,
    kind: CompanionWindowKind,
    click_through: bool,
    scale: f32,
) {
    platform::configure_companion_window(title, kind, click_through, scale);
}
