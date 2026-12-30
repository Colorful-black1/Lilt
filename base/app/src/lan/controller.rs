//! LAN library sharing client for the desktop app: discovery, pairing, trusted
//! resume, SSE notifications, statistics outbox and on-demand audio caching.
//! All network I/O runs on background threads; the egui thread only reads
//! snapshots and polls channel events.

use super::protocol::*;
use crate::library;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const LAN_QUEUE_ID: u64 = u64::MAX - 1;
pub const LAN_KEY_PREFIX: &str = "lan:";
const SSE_PRESENCE_EVERY: Duration = Duration::from_secs(10);
const PRESENCE_FAILURE_LIMIT: u32 = 3;

static ID_COUNTER: AtomicU64 = AtomicU64::new(1);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn random_hex(bytes: usize) -> String {
    let mut data = vec![0u8; bytes];
    if !fill_secure_random(&mut data) {
        let seed =
            now_ms() ^ ((std::process::id() as u64) << 32) ^ (&data as *const _ as usize as u64);
        for (index, byte) in data.iter_mut().enumerate() {
            *byte = ((seed.rotate_left((index % 63) as u32)) & 0xff) as u8;
        }
    }
    data.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn fill_secure_random(buffer: &mut [u8]) -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::Security::Cryptography::{
            BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        };
        let status = unsafe { BCryptGenRandom(None, buffer, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
        if status.0 >= 0 {
            return true;
        }
    }
    false
}

fn next_id(prefix: &str) -> String {
    let sequence = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{}-{}-{}", now_ms(), std::process::id(), sequence)
}

pub fn new_event_id(prefix: &str) -> String {
    next_id(prefix)
}

pub fn now_millis() -> u64 {
    now_ms()
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PairedPhone {
    pub phone_id: String,
    pub phone_name: String,
    pub host: String,
    pub port: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
struct LanConfig {
    device_id: String,
    device_token: String,
    paired: Option<PairedPhone>,
    outbox: Vec<OutboxEvent>,
}

impl LanConfig {
    fn ensure_identity(&mut self) {
        if self.device_id.trim().is_empty() {
            self.device_id = format!("pc-{}", &random_hex(12)[..16]);
        }
        if self.device_token.trim().len() < 32 {
            self.device_token = random_hex(32);
        }
    }
}

fn config_path() -> PathBuf {
    library::data_dir().join("lan.json")
}

fn load_config() -> LanConfig {
    let mut config = fs::read_to_string(config_path())
        .ok()
        .and_then(|text| serde_json::from_str::<LanConfig>(&text).ok())
        .unwrap_or_default();
    if let Some(encoded) = config.device_token.strip_prefix("dpapi:") {
        let decoded = decode_hex(encoded)
            .and_then(|bytes| unprotect_secret(&bytes))
            .and_then(|bytes| String::from_utf8(bytes).ok());
        match decoded {
            Some(token) => config.device_token = token,
            None => {
                // The credential was protected for another Windows user or
                // machine: forget the pairing instead of leaking an unusable
                // ciphertext as a bearer token.
                config.device_token.clear();
                config.paired = None;
                config.outbox.clear();
            }
        }
    }
    config.ensure_identity();
    config
}

fn save_config(config: &LanConfig) {
    let dir = library::data_dir();
    let _ = fs::create_dir_all(&dir);
    let path = config_path();
    let tmp = path.with_extension("json.tmp");
    let mut stored = config.clone();
    if !stored.device_token.is_empty() && !stored.device_token.starts_with("dpapi:") {
        if let Some(protected) = protect_secret(stored.device_token.as_bytes()) {
            stored.device_token = format!("dpapi:{}", encode_hex(&protected));
        }
    }
    if let Ok(text) = serde_json::to_string_pretty(&stored) {
        if fs::write(&tmp, text).is_ok() {
            let _ = fs::remove_file(&path);
            let _ = fs::rename(&tmp, &path);
        }
    }
}

fn encode_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn decode_hex(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&text[index..index + 2], 16).ok())
        .collect()
}

/// Protect a secret for the current Windows user with DPAPI (no extra prompt).
#[cfg(target_os = "windows")]
fn protect_secret(data: &[u8]) -> Option<Vec<u8>> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        CryptProtectData(
            &input,
            PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .ok()?;
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
        Some(bytes)
    }
}

#[cfg(target_os = "windows")]
fn unprotect_secret(data: &[u8]) -> Option<Vec<u8>> {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    unsafe {
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB::default();
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )
        .ok()?;
        let bytes = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
        Some(bytes)
    }
}

#[cfg(not(target_os = "windows"))]
fn protect_secret(_data: &[u8]) -> Option<Vec<u8>> {
    None
}

#[cfg(not(target_os = "windows"))]
fn unprotect_secret(_data: &[u8]) -> Option<Vec<u8>> {
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LanStatus {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    Offline,
}

#[derive(Clone, Debug)]
pub struct DownloadStatus {
    pub received: u64,
    pub total: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct LanUiState {
    pub status: LanStatus,
    pub discovering: bool,
    pub error: Option<String>,
    pub phones: Vec<DiscoveredPhone>,
    pub paired: Option<PairedPhone>,
    pub session: Option<SessionInfo>,
    pub library: Option<LibrarySnapshot>,
    pub stats: Option<StatsSnapshot>,
    pub loading_library: bool,
    pub loading_stats: bool,
    pub downloads: HashMap<u64, DownloadStatus>,
    pub sync_error: Option<String>,
    pub pending_events: usize,
}

impl Default for LanUiState {
    fn default() -> Self {
        Self {
            status: LanStatus::Disconnected,
            discovering: false,
            error: None,
            phones: Vec::new(),
            paired: None,
            session: None,
            library: None,
            stats: None,
            loading_library: false,
            loading_stats: false,
            downloads: HashMap::new(),
            sync_error: None,
            pending_events: 0,
        }
    }
}

/// Events handed to `LiltApp` after background work completes.
#[derive(Clone, Debug)]
pub enum LanEvent {
    Connected(SessionInfo),
    Disconnected {
        message: Option<String>,
    },
    Unpaired,
    LibraryUpdated(LibrarySnapshot),
    StatsUpdated(StatsSnapshot),
    DownloadProgress {
        media_id: u64,
        received: u64,
        total: Option<u64>,
    },
    DownloadReady {
        media_id: u64,
        path: PathBuf,
    },
    DownloadFailed {
        media_id: u64,
        message: String,
    },
}

#[derive(Clone, Debug)]
enum ConnectKind {
    Pair,
    Resume,
}

#[derive(Clone, Debug)]
struct ConnectFailure {
    message: String,
    unauthorized: bool,
}

impl ConnectFailure {
    fn new(message: impl Into<String>, unauthorized: bool) -> Self {
        Self {
            message: message.into(),
            unauthorized,
        }
    }
    fn none(message: impl Into<String>) -> Self {
        Self::new(message, false)
    }
}

enum NetEvent {
    DiscoverDone(Result<Vec<DiscoveredPhone>, String>),
    ConnectDone {
        kind: ConnectKind,
        result: Result<SessionInfo, ConnectFailure>,
    },
    SseReady {
        generation: u64,
        library_revision: String,
        stats_revision: String,
    },
    LibraryChanged {
        generation: u64,
    },
    StatsChanged {
        generation: u64,
    },
    SseEnded {
        generation: u64,
        reason: Option<String>,
        error: Option<String>,
    },
    PresenceLost {
        generation: u64,
        message: String,
    },
    EventsAck {
        generation: u64,
        response: EventsResponse,
    },
    LibraryFetched {
        generation: u64,
        result: Result<LibrarySnapshot, String>,
    },
    StatsFetched {
        generation: u64,
        result: Result<StatsSnapshot, String>,
    },
    DownloadProgress {
        generation: u64,
        media_id: u64,
        received: u64,
        total: Option<u64>,
    },
    DownloadDone {
        generation: u64,
        media_id: u64,
        path: PathBuf,
    },
    DownloadFailed {
        generation: u64,
        media_id: u64,
        message: String,
    },
}

struct ActiveSession {
    generation: u64,
    base_url: String,
    session: SessionInfo,
    stop: Arc<AtomicBool>,
    downloads: HashMap<u64, Arc<AtomicBool>>,
    library_inflight: bool,
    stats_inflight: bool,
}

struct ReconnectState {
    active: bool,
    attempts: u32,
    next_at: Option<Instant>,
}

pub struct LanController {
    tx: Sender<NetEvent>,
    rx: Receiver<NetEvent>,
    config: Arc<Mutex<LanConfig>>,
    pub ui: LanUiState,
    active: Option<ActiveSession>,
    generation: u64,
    reconnect: ReconnectState,
    auth_blocked: bool,
    pending_public: Vec<LanEvent>,
}

impl LanController {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let config = Arc::new(Mutex::new(load_config()));
        let paired = config.lock().ok().and_then(|c| c.paired.clone());
        let pending = config.lock().map(|c| c.outbox.len()).unwrap_or(0);
        Self {
            tx,
            rx,
            config,
            ui: LanUiState {
                status: LanStatus::Disconnected,
                paired,
                pending_events: pending,
                ..LanUiState::default()
            },
            active: None,
            generation: 0,
            reconnect: ReconnectState {
                active: false,
                attempts: 0,
                next_at: None,
            },
            auth_blocked: false,
            pending_public: Vec::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.ui.status == LanStatus::Connected && self.active.is_some()
    }

    pub fn start_discovery(&mut self) {
        if self.ui.discovering || self.ui.status == LanStatus::Connected {
            return;
        }
        self.ui.discovering = true;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let phones = discover_phones(Duration::from_millis(1_700));
            let _ = tx.send(NetEvent::DiscoverDone(Ok(phones)));
        });
    }

    pub fn pair(&mut self, phone: DiscoveredPhone, code: String) {
        let code = code.trim().replace(' ', "");
        if code.len() != 6 || !code.chars().all(|ch| ch.is_ascii_digit()) {
            self.ui.error = Some("请输入手机显示的 6 位匹配码".to_owned());
            return;
        }
        self.stop_active(false);
        self.reconnect.active = false;
        self.auth_blocked = false;
        self.ui.status = LanStatus::Connecting;
        self.ui.error = None;
        self.ui.library = None;
        self.ui.stats = None;
        self.ui.session = None;
        let tx = self.tx.clone();
        let config = self.config.clone();
        thread::spawn(move || {
            let result = perform_pair(&config, &phone, &code);
            let _ = tx.send(NetEvent::ConnectDone {
                kind: ConnectKind::Pair,
                result,
            });
        });
    }

    /// Fallback for environments where UDP broadcast is unavailable (or for
    /// automation): verify the phone over HTTP and pair by address.
    pub fn pair_manual(&mut self, host: &str, port: u16, code: &str) -> bool {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(4))
            .build();
        let Ok(response) = agent.get(&format!("http://{host}:{port}/v1/info")).call() else {
            self.ui.error = Some("无法连接该地址上的手机，请确认共享已开启。".to_owned());
            return false;
        };
        let Ok(value) = read_json::<serde_json::Value>(response, 256 * 1024) else {
            self.ui.error = Some("手机返回的信息无法识别。".to_owned());
            return false;
        };
        let Some(phone_id) = value.get("phoneId").and_then(|v| v.as_str()) else {
            self.ui.error = Some("该地址不是正在共享的 Lilt 手机。".to_owned());
            return false;
        };
        if value.get("protocol").and_then(|v| v.as_u64()) != Some(LAN_PROTOCOL as u64) {
            self.ui.error = Some("手机与电脑的 Lilt 协议版本不一致，请更新两端。".to_owned());
            return false;
        }
        let phone = DiscoveredPhone {
            phone_id: phone_id.to_owned(),
            phone_name: value
                .get("phoneName")
                .and_then(|v| v.as_str())
                .unwrap_or("Android")
                .to_owned(),
            host: host.to_owned(),
            port,
        };
        self.ui.phones = vec![phone.clone()];
        self.pair(phone, code.to_owned());
        true
    }

    pub fn reconnect_now(&mut self) {
        if self.active.is_some() {
            return;
        }
        let paired = self.ui.paired.clone();
        let Some(phone) = paired else {
            self.ui.error = Some("还没有配对的手机，请先查找并配对".to_owned());
            return;
        };
        self.auth_blocked = false;
        self.ui.error = None;
        self.ui.status = LanStatus::Connecting;
        self.reconnect.active = false;
        self.spawn_resume(phone);
    }

    pub fn disconnect(&mut self) {
        self.reconnect.active = false;
        self.stop_active(true);
        self.ui.status = LanStatus::Disconnected;
        self.ui.error = None;
        self.ui.session = None;
        self.ui.library = None;
        self.ui.stats = None;
        self.ui.loading_library = false;
        self.ui.loading_stats = false;
        self.ui.downloads.clear();
        self.pending_public
            .push(LanEvent::Disconnected { message: None });
    }

    pub fn unpair(&mut self) {
        self.reconnect.active = false;
        self.stop_active(true);
        if let Ok(mut config) = self.config.lock() {
            config.paired = None;
            config.outbox.clear();
            save_config(&config);
        }
        self.ui.paired = None;
        self.ui.status = LanStatus::Disconnected;
        self.ui.error = None;
        self.ui.session = None;
        self.ui.library = None;
        self.ui.stats = None;
        self.ui.downloads.clear();
        self.ui.pending_events = 0;
        self.pending_public.push(LanEvent::Unpaired);
    }

    fn spawn_resume(&mut self, phone: PairedPhone) {
        let tx = self.tx.clone();
        let config = self.config.clone();
        thread::spawn(move || {
            let result = perform_resume(&config, &phone);
            let _ = tx.send(NetEvent::ConnectDone {
                kind: ConnectKind::Resume,
                result,
            });
        });
    }

    fn stop_active(&mut self, leave: bool) {
        if let Some(active) = self.active.take() {
            active.stop.store(true, Ordering::Relaxed);
            for flag in active.downloads.values() {
                flag.store(true, Ordering::Relaxed);
            }
            if leave && self.ui.status == LanStatus::Connected {
                let base = active.base_url.clone();
                let token = active.session.session_token.clone();
                thread::spawn(move || {
                    let _ = api_post_json(
                        &api_agent(),
                        &format!("{base}/v1/session/leave"),
                        Some(&token),
                        &serde_json::json!({}),
                        Duration::from_secs(4),
                    );
                });
            }
        }
    }

    pub fn tick(&mut self) {
        if self.reconnect.active && self.active.is_none() && !self.auth_blocked {
            let due = self.reconnect.next_at.is_none_or(|at| Instant::now() >= at);
            if due {
                if let Some(phone) = self.ui.paired.clone() {
                    let silent = self.reconnect.attempts > 0;
                    self.ui.status = if silent {
                        LanStatus::Reconnecting
                    } else {
                        LanStatus::Connecting
                    };
                    // Clear the schedule while this attempt is in flight; a
                    // transient failure re-arms it with backoff.
                    self.reconnect.active = false;
                    self.reconnect.next_at = None;
                    self.spawn_resume(phone);
                } else {
                    self.reconnect.active = false;
                }
            }
        }
    }

    /// Drains background completions and turns them into UI-facing events.
    pub fn poll(&mut self) -> Vec<LanEvent> {
        while let Ok(event) = self.rx.try_recv() {
            self.handle_net_event(event);
        }
        std::mem::take(&mut self.pending_public)
    }

    fn handle_net_event(&mut self, event: NetEvent) {
        match event {
            NetEvent::DiscoverDone(result) => {
                self.ui.discovering = false;
                match result {
                    Ok(phones) => {
                        self.ui.phones = phones;
                        if self.ui.phones.is_empty() {
                            self.ui.error = Some(
                                "没有发现正在共享的手机。请确认手机已开启共享，并与电脑处于同一 Wi-Fi 或手机热点。".to_owned(),
                            );
                        }
                    }
                    Err(error) => self.ui.error = Some(error),
                }
            }
            NetEvent::ConnectDone { kind, result } => match result {
                Ok(session) => {
                    let connected = self.finish_connect(session);
                    if let Some(session) = connected {
                        self.pending_public.push(LanEvent::Connected(session));
                    }
                }
                Err(failure) => {
                    let is_resume = matches!(kind, ConnectKind::Resume);
                    self.reconnect.active = false;
                    if is_resume {
                        if failure.unauthorized {
                            self.auth_blocked = true;
                            self.ui.status = LanStatus::Offline;
                            self.ui.error = Some(
                                "手机已解除配对或重置了共享，请在手机上重新开启共享并重新配对。"
                                    .to_owned(),
                            );
                        } else {
                            self.reconnect.attempts = self.reconnect.attempts.saturating_add(1);
                            if self.reconnect.attempts > 3 {
                                self.reconnect.active = false;
                                self.auth_blocked = false;
                                self.ui.status = LanStatus::Offline;
                                self.ui.error = Some(
                                    "无法重新连接手机。请确认手机仍开启共享，并与电脑处于同一 Wi-Fi 或热点。"
                                        .to_owned(),
                                );
                            } else {
                                self.reconnect.active = true;
                                let delay_secs = 1u64 << (self.reconnect.attempts - 1).min(3);
                                self.reconnect.next_at =
                                    Some(Instant::now() + Duration::from_secs(delay_secs));
                                self.ui.status = LanStatus::Reconnecting;
                                self.ui.error =
                                    Some(format!("{}（{} 秒后重试）", failure.message, delay_secs));
                            }
                        }
                    } else {
                        self.ui.status = LanStatus::Disconnected;
                        self.ui.error = Some(failure.message);
                    }
                }
            },
            NetEvent::SseReady {
                generation,
                library_revision,
                stats_revision,
            } => {
                if self
                    .active
                    .as_ref()
                    .is_none_or(|active| active.generation != generation)
                {
                    return;
                }
                self.ui.status = LanStatus::Connected;
                self.ui.error = None;
                self.ui.sync_error = None;
                let need_library = self
                    .ui
                    .library
                    .as_ref()
                    .is_none_or(|lib| lib.revision != library_revision);
                let need_stats = self
                    .ui
                    .stats
                    .as_ref()
                    .is_none_or(|stats| stats.revision != stats_revision);
                if need_library {
                    if let Some(active) = self.current_active(generation) {
                        active.library_inflight = false;
                    }
                    self.spawn_fetch_library(generation);
                }
                if need_stats {
                    if let Some(active) = self.current_active(generation) {
                        active.stats_inflight = false;
                    }
                    self.spawn_fetch_stats(generation);
                }
            }
            NetEvent::LibraryChanged { generation, .. } => {
                if let Some(active) = self.current_active(generation) {
                    if !active.library_inflight {
                        self.spawn_fetch_library(generation);
                    }
                }
            }
            NetEvent::StatsChanged { generation, .. } => {
                if let Some(active) = self.current_active(generation) {
                    if !active.stats_inflight {
                        self.spawn_fetch_stats(generation);
                    }
                }
            }
            NetEvent::SseEnded {
                generation,
                reason,
                error,
            } => {
                if self
                    .active
                    .as_ref()
                    .is_none_or(|active| active.generation != generation)
                {
                    return;
                }
                let fatal_bye = matches!(
                    reason.as_deref(),
                    Some("stopped" | "unpaired" | "replaced" | "disconnected")
                );
                if let Some(active) = self.active.take() {
                    active.stop.store(true, Ordering::Relaxed);
                    for flag in active.downloads.values() {
                        flag.store(true, Ordering::Relaxed);
                    }
                }
                self.ui.downloads.clear();
                self.ui.loading_library = false;
                self.ui.loading_stats = false;
                if fatal_bye {
                    self.reconnect.active = false;
                    self.ui.status = LanStatus::Offline;
                    let message = match reason.as_deref() {
                        Some("unpaired") => "手机已解除配对，需要重新配对。",
                        Some("replaced") => "另一台电脑已连接这部手机，本机连接已断开。",
                        _ => "手机已停止共享或断开连接。",
                    };
                    self.ui.error = Some(message.to_owned());
                    self.pending_public.push(LanEvent::Disconnected {
                        message: Some(message.to_owned()),
                    });
                } else {
                    let message = error.unwrap_or_else(|| "与手机的连接已断开".to_owned());
                    self.begin_reconnect(&message);
                    self.pending_public.push(LanEvent::Disconnected {
                        message: Some(message),
                    });
                }
            }
            NetEvent::PresenceLost {
                generation,
                message,
            } => {
                if self
                    .active
                    .as_ref()
                    .is_none_or(|active| active.generation != generation)
                {
                    return;
                }
                if let Some(active) = self.active.take() {
                    active.stop.store(true, Ordering::Relaxed);
                    for flag in active.downloads.values() {
                        flag.store(true, Ordering::Relaxed);
                    }
                }
                self.ui.downloads.clear();
                self.ui.loading_library = false;
                self.ui.loading_stats = false;
                self.begin_reconnect(&message);
                self.pending_public.push(LanEvent::Disconnected {
                    message: Some(message),
                });
            }
            NetEvent::EventsAck {
                generation,
                response,
            } => {
                if self
                    .active
                    .as_ref()
                    .is_none_or(|active| active.generation != generation)
                {
                    return;
                }
                if let Ok(mut config) = self.config.lock() {
                    let ids: std::collections::HashSet<&str> = response
                        .results
                        .iter()
                        .map(|item| item.event_id.as_str())
                        .collect();
                    let before = config.outbox.len();
                    config
                        .outbox
                        .retain(|event| !ids.contains(event.event_id.as_str()));
                    if config.outbox.len() != before {
                        save_config(&config);
                    }
                    self.ui.pending_events = config.outbox.len();
                }
                self.ui.sync_error = None;
                let current_rev = self
                    .ui
                    .stats
                    .as_ref()
                    .map(|s| s.revision.as_str())
                    .unwrap_or("");
                if !response.stats_revision.is_empty() && response.stats_revision != current_rev {
                    if let Some(active) = self.current_active(generation) {
                        if !active.stats_inflight {
                            self.spawn_fetch_stats(generation);
                        }
                    }
                }
            }
            NetEvent::LibraryFetched { generation, result } => {
                let Some(active) = self.current_active(generation) else {
                    return;
                };
                active.library_inflight = false;
                match result {
                    Ok(snapshot) => {
                        self.ui.loading_library = false;
                        let base = library_content_signature(&snapshot);
                        self.ui.sync_error = None;
                        let _ = base;
                        self.ui.library = Some(snapshot.clone());
                        self.pending_public.push(LanEvent::LibraryUpdated(snapshot));
                    }
                    Err(error) => {
                        self.ui.loading_library = false;
                        self.ui.sync_error = Some(error);
                    }
                }
            }
            NetEvent::StatsFetched { generation, result } => {
                let Some(active) = self.current_active(generation) else {
                    return;
                };
                active.stats_inflight = false;
                match result {
                    Ok(snapshot) => {
                        self.ui.loading_stats = false;
                        self.ui.sync_error = None;
                        self.ui.stats = Some(snapshot.clone());
                        self.pending_public.push(LanEvent::StatsUpdated(snapshot));
                    }
                    Err(error) => {
                        self.ui.loading_stats = false;
                        self.ui.sync_error = Some(error);
                    }
                }
            }
            NetEvent::DownloadProgress {
                generation,
                media_id,
                received,
                total,
            } => {
                if self.current_active(generation).is_none() {
                    return;
                }
                if let Some(status) = self.ui.downloads.get_mut(&media_id) {
                    status.received = received;
                    status.total = total;
                }
                self.pending_public.push(LanEvent::DownloadProgress {
                    media_id,
                    received,
                    total,
                });
            }
            NetEvent::DownloadDone {
                generation,
                media_id,
                path,
            } => {
                if self.current_active(generation).is_none() {
                    return;
                }
                self.ui.downloads.remove(&media_id);
                if let Some(active) = self.active.as_mut() {
                    active.downloads.remove(&media_id);
                }
                self.pending_public
                    .push(LanEvent::DownloadReady { media_id, path });
            }
            NetEvent::DownloadFailed {
                generation,
                media_id,
                message,
            } => {
                if self.current_active(generation).is_none() {
                    return;
                }
                self.ui.downloads.remove(&media_id);
                if let Some(active) = self.active.as_mut() {
                    active.downloads.remove(&media_id);
                }
                self.pending_public
                    .push(LanEvent::DownloadFailed { media_id, message });
            }
        }
    }

    fn begin_reconnect(&mut self, message: &str) {
        if self.ui.paired.is_none() {
            self.ui.status = LanStatus::Disconnected;
            self.ui.error = Some(message.to_owned());
            return;
        }
        self.auth_blocked = false;
        self.reconnect.active = true;
        self.reconnect.attempts = 0;
        self.reconnect.next_at = Some(Instant::now());
        self.ui.status = LanStatus::Reconnecting;
        self.ui.error = Some(message.to_owned());
    }

    fn current_active(&mut self, generation: u64) -> Option<&mut ActiveSession> {
        self.active
            .as_mut()
            .filter(|active| active.generation == generation)
    }

    fn finish_connect(&mut self, session: SessionInfo) -> Option<SessionInfo> {
        // Resolve the actual endpoint that answered. perform_pair/perform_resume
        // already persisted it on success; read it back from config.
        let paired = self.config.lock().ok().and_then(|c| c.paired.clone())?;
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        let base_url = format!("http://{}:{}", paired.host, paired.port);
        let stop = Arc::new(AtomicBool::new(false));
        let paired_before = self.ui.paired.clone();
        let different_phone = paired_before
            .as_ref()
            .is_some_and(|old| old.phone_id != paired.phone_id);
        if different_phone {
            self.ui.library = None;
            self.ui.stats = None;
        }
        self.ui.paired = Some(paired.clone());
        self.ui.session = Some(session.clone());
        self.ui.status = LanStatus::Connected;
        self.ui.error = None;
        self.ui.discovering = false;
        self.ui.loading_library = self.ui.library.is_none();
        self.ui.loading_stats = self.ui.stats.is_none();
        self.ui.sync_error = None;
        self.reconnect.active = false;
        self.auth_blocked = false;
        let active = ActiveSession {
            generation,
            base_url: base_url.clone(),
            session: session.clone(),
            stop: stop.clone(),
            downloads: HashMap::new(),
            library_inflight: false,
            stats_inflight: false,
        };
        self.active = Some(active);
        self.spawn_sse(
            generation,
            base_url.clone(),
            session.session_token.clone(),
            stop.clone(),
        );
        self.spawn_sync(generation, base_url, session.session_token.clone(), stop);
        Some(session)
    }

    fn spawn_sse(&self, generation: u64, base_url: String, token: String, stop: Arc<AtomicBool>) {
        let tx = self.tx.clone();
        thread::spawn(move || sse_loop(tx, generation, base_url, token, stop));
    }

    fn spawn_sync(&self, generation: u64, base_url: String, token: String, stop: Arc<AtomicBool>) {
        let tx = self.tx.clone();
        let config = self.config.clone();
        thread::spawn(move || sync_loop(tx, generation, base_url, token, stop, config));
    }

    fn spawn_fetch_library(&mut self, generation: u64) {
        let Some(active) = self.active.as_mut().filter(|a| a.generation == generation) else {
            return;
        };
        if active.library_inflight {
            return;
        }
        active.library_inflight = true;
        self.ui.loading_library = true;
        let base = active.base_url.clone();
        let token = active.session.session_token.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = api_get_json::<LibrarySnapshot>(
                &api_agent(),
                &format!("{base}/v1/library"),
                &token,
                64 * 1024 * 1024,
            )
            .map_err(|error| error.message);
            let _ = tx.send(NetEvent::LibraryFetched { generation, result });
        });
    }

    fn spawn_fetch_stats(&mut self, generation: u64) {
        let Some(active) = self.active.as_mut().filter(|a| a.generation == generation) else {
            return;
        };
        if active.stats_inflight {
            return;
        }
        active.stats_inflight = true;
        self.ui.loading_stats = true;
        let base = active.base_url.clone();
        let token = active.session.session_token.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = api_get_json::<StatsSnapshot>(
                &api_agent(),
                &format!("{base}/v1/stats"),
                &token,
                16 * 1024 * 1024,
            )
            .map_err(|error| error.message);
            let _ = tx.send(NetEvent::StatsFetched { generation, result });
        });
    }

    // ---- data helpers used by the UI/player -------------------------------

    pub fn active_phone_id(&self) -> Option<&str> {
        self.ui.paired.as_ref().map(|phone| phone.phone_id.as_str())
    }

    pub fn queue_event(&mut self, event: OutboxEvent) {
        let Ok(mut config) = self.config.lock() else {
            return;
        };
        let mut changed = false;
        if event.kind == "listen" {
            if let Some(play_id) = event.play_id.as_deref() {
                let incoming_total = event.total_ms.unwrap_or(0);
                if let Some(existing) = config
                    .outbox
                    .iter_mut()
                    .find(|item| item.kind == "listen" && item.play_id.as_deref() == Some(play_id))
                {
                    let existing_total = existing.total_ms.unwrap_or(0);
                    if incoming_total > existing_total {
                        existing.event_id = event.event_id;
                        existing.occurred_at = event.occurred_at;
                        existing.total_ms = Some(incoming_total);
                        changed = true;
                    }
                } else {
                    config.outbox.push(event);
                    changed = true;
                }
            }
        } else if !config
            .outbox
            .iter()
            .any(|item| item.event_id == event.event_id)
        {
            config.outbox.push(event);
            changed = true;
        }
        if changed {
            while config.outbox.len() > 600 {
                // Never drop listen checkpoints first; oldest history/count
                // events are the safest to trim if a phone stays offline.
                if let Some(index) = config.outbox.iter().position(|item| item.kind != "listen") {
                    config.outbox.remove(index);
                } else {
                    break;
                }
            }
            self.ui.pending_events = config.outbox.len();
            save_config(&config);
        }
    }

    pub fn cached_path(phone_id: &str, song: &RemoteSong) -> PathBuf {
        let dir = cache_dir(phone_id);
        let ext = infer_extension(song);
        let size = song.size;
        dir.join(format!("{}-{}.{}", song.id, size, ext))
    }

    pub fn cached_file(phone_id: &str, song: &RemoteSong) -> Option<PathBuf> {
        let path = Self::cached_path(phone_id, song);
        let ok = fs::metadata(&path)
            .map(|meta| meta.is_file() && (song.size == 0 || meta.len() == song.size))
            .unwrap_or(false);
        ok.then_some(path)
    }

    pub fn cached_file_now(&self, phone_id: &str, song: &RemoteSong) -> Option<PathBuf> {
        Self::cached_file(phone_id, song)
    }

    /// Starts an on-demand download when needed. Returns the cached path
    /// immediately if it already exists. Results arrive through `poll()`.
    pub fn request_download(&mut self, song: &RemoteSong, prefetch: bool) {
        let Some(phone_id) = self.active_phone_id().map(str::to_owned) else {
            if !prefetch {
                self.pending_public.push(LanEvent::DownloadFailed {
                    media_id: song.id,
                    message: "手机尚未连接".to_owned(),
                });
            }
            return;
        };
        if Self::cached_file(&phone_id, song).is_some() {
            let path = Self::cached_path(&phone_id, song);
            self.pending_public.push(LanEvent::DownloadReady {
                media_id: song.id,
                path,
            });
            return;
        }
        let Some(active) = self.active.as_mut() else {
            if !prefetch {
                self.pending_public.push(LanEvent::DownloadFailed {
                    media_id: song.id,
                    message: "手机尚未连接".to_owned(),
                });
            }
            return;
        };
        if active.downloads.contains_key(&song.id) {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        active.downloads.insert(song.id, cancel.clone());
        self.ui.downloads.insert(
            song.id,
            DownloadStatus {
                received: 0,
                total: if song.size > 0 { Some(song.size) } else { None },
            },
        );
        let generation = active.generation;
        let base = active.base_url.clone();
        let token = active.session.session_token.clone();
        let stop = active.stop.clone();
        let dest = Self::cached_path(&phone_id, song);
        let media_id = song.id;
        let expected_size = song.size;
        let tx = self.tx.clone();
        thread::spawn(move || {
            download_thread(
                tx,
                generation,
                base,
                token,
                stop,
                cancel,
                media_id,
                dest,
                expected_size,
            );
        });
    }

    pub fn cancel_download(&mut self, media_id: u64) {
        if let Some(active) = self.active.as_mut() {
            if let Some(flag) = active.downloads.remove(&media_id) {
                flag.store(true, Ordering::Relaxed);
            }
        }
        self.ui.downloads.remove(&media_id);
    }

    /// Endpoint + session token for background cover/lyrics fetches.
    pub fn media_target(&self) -> Option<(String, String)> {
        self.active.as_ref().map(|active| {
            (
                active.base_url.clone(),
                active.session.session_token.clone(),
            )
        })
    }

    pub fn outbox_count(&self) -> usize {
        self.config.lock().map(|c| c.outbox.len()).unwrap_or(0)
    }
}

fn library_content_signature(snapshot: &LibrarySnapshot) -> String {
    // Kept for callers that want to log a concise content length; revisions
    // themselves are issued by the phone.
    format!("{}:{}", snapshot.songs.len(), snapshot.playlists.len())
}

fn cache_dir(phone_id: &str) -> PathBuf {
    library::data_dir().join("lan-cache").join(phone_id)
}

pub fn cover_cache_path(phone_id: &str, media_id: u64) -> PathBuf {
    cache_dir(phone_id).join(format!("cover-{media_id}.img"))
}

pub fn fetch_cover_blocking(base: &str, token: &str, media_id: u64) -> Result<Vec<u8>, String> {
    let url = format!("{base}/v1/songs/{media_id}/cover");
    let response = api_agent()
        .get(&url)
        .set("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(|error| api_error_message(error, "封面读取失败"))?;
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(8 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.is_empty() {
        return Err("手机没有这首歌的封面".to_owned());
    }
    Ok(bytes)
}

pub fn fetch_lyrics_blocking(
    base: &str,
    token: &str,
    media_id: u64,
) -> Result<LyricsPayload, String> {
    let url = format!("{base}/v1/songs/{media_id}/lyrics");
    api_get_json::<LyricsPayload>(&api_agent(), &url, token, 2 * 1024 * 1024)
        .map_err(|error| error.message)
}

fn infer_extension(song: &RemoteSong) -> String {
    if let Some(ext) = Path::new(&song.display_name)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
    {
        if !ext.is_empty() && ext.len() <= 5 && ext.chars().all(|ch| ch.is_ascii_alphanumeric()) {
            return ext;
        }
    }
    match song.mime.to_ascii_lowercase().as_str() {
        "audio/mpeg" | "audio/mp3" => "mp3".to_owned(),
        "audio/flac" | "audio/x-flac" => "flac".to_owned(),
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" => "m4a".to_owned(),
        "audio/wav" | "audio/x-wav" | "audio/wave" => "wav".to_owned(),
        "audio/ogg" | "application/ogg" => "ogg".to_owned(),
        "audio/aac" => "aac".to_owned(),
        "audio/opus" => "opus".to_owned(),
        _ => "audio".to_owned(),
    }
}

// ---- blocking HTTP / discovery helpers ------------------------------------

struct ApiError {
    message: String,
    unauthorized: bool,
}

impl ApiError {
    fn new(message: impl Into<String>, unauthorized: bool) -> Self {
        Self {
            message: message.into(),
            unauthorized,
        }
    }
}

fn api_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(12))
        .timeout_write(Duration::from_secs(10))
        .build()
}

fn sse_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(15))
        .timeout_write(Duration::from_secs(10))
        .build()
}

fn download_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(30))
        .timeout_write(Duration::from_secs(10))
        .build()
}

fn api_error_message(error: ureq::Error, fallback: &str) -> String {
    match error {
        ureq::Error::Status(code, response) => {
            let body = response.into_string().unwrap_or_default();
            let message = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|value| {
                    value
                        .get("message")
                        .and_then(|v| v.as_str())
                        .map(str::to_owned)
                });
            match message {
                Some(message) => format!("{message} ({code})"),
                None => format!("{fallback} ({code})"),
            }
        }
        ureq::Error::Transport(transport) => format!("{fallback}: {transport}"),
    }
}

fn classify_http_error(error: ureq::Error, fallback: &str) -> (String, bool) {
    match error {
        ureq::Error::Status(code, response) => {
            let unauthorized = code == 401 || code == 403;
            let body = response.into_string().unwrap_or_default();
            let message = serde_json::from_str::<serde_json::Value>(&body)
                .ok()
                .and_then(|value| {
                    value
                        .get("message")
                        .and_then(|v| v.as_str())
                        .map(str::to_owned)
                });
            let message = match message {
                Some(message) => format!("{message} ({code})"),
                None => format!("{fallback} ({code})"),
            };
            (message, unauthorized)
        }
        ureq::Error::Transport(transport) => (format!("{fallback}: {transport}"), false),
    }
}

fn read_json<T: serde::de::DeserializeOwned>(
    response: ureq::Response,
    limit: u64,
) -> Result<T, String> {
    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(limit)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("读取手机响应失败: {error}"))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("手机返回的数据无法解析: {error}"))
}

fn api_post_json(
    agent: &ureq::Agent,
    url: &str,
    token: Option<&str>,
    body: &serde_json::Value,
    _timeout: Duration,
) -> Result<ureq::Response, ApiError> {
    let mut request = agent.post(url).set("Content-Type", "application/json");
    if let Some(token) = token {
        request = request.set("Authorization", &format!("Bearer {token}"));
    }
    match request.send_string(&body.to_string()) {
        Ok(response) => Ok(response),
        Err(error) => {
            let (message, unauthorized) = classify_http_error(error, "手机请求失败");
            Err(ApiError::new(message, unauthorized))
        }
    }
}

fn api_get_json<T: serde::de::DeserializeOwned>(
    agent: &ureq::Agent,
    url: &str,
    token: &str,
    limit: u64,
) -> Result<T, ApiError> {
    let request = agent
        .get(url)
        .set("Authorization", &format!("Bearer {token}"));
    match request.call() {
        Ok(response) => read_json(response, limit).map_err(|message| ApiError::new(message, false)),
        Err(error) => {
            let (message, unauthorized) = classify_http_error(error, "读取手机数据失败");
            Err(ApiError::new(message, unauthorized))
        }
    }
}

fn broadcast_targets() -> Vec<SocketAddr> {
    let mut targets = vec![SocketAddr::new(
        IpAddr::V4(Ipv4Addr::BROADCAST),
        LAN_DISCOVERY_PORT,
    )];
    #[cfg(target_os = "windows")]
    unsafe {
        use windows::Win32::NetworkManagement::IpHelper::{GetIpAddrTable, MIB_IPADDRTABLE};
        let mut size = 0u32;
        let _ = GetIpAddrTable(None, &mut size, false);
        if size >= std::mem::size_of::<MIB_IPADDRTABLE>() as u32 {
            let mut buffer = vec![0u8; size as usize];
            let table = buffer.as_mut_ptr() as *mut MIB_IPADDRTABLE;
            if GetIpAddrTable(Some(table), &mut size, false) == 0 {
                let count = (*table).dwNumEntries as usize;
                let rows = std::slice::from_raw_parts((*table).table.as_ptr(), count);
                for row in rows {
                    let ip = u32::from_be(row.dwAddr);
                    let mask = u32::from_be(row.dwMask);
                    if ip == 0 || ip >> 24 == 127 || (ip >> 24 == 169 && ip >> 16 & 0xff == 254) {
                        continue;
                    }
                    let broadcast = Ipv4Addr::from(ip | !mask);
                    let target = SocketAddr::new(IpAddr::V4(broadcast), LAN_DISCOVERY_PORT);
                    if !targets.contains(&target) {
                        targets.push(target);
                    }
                }
            }
        }
    }
    targets
}

pub fn discover_phones(timeout: Duration) -> Vec<DiscoveredPhone> {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(socket) => socket,
        Err(_) => return Vec::new(),
    };
    let _ = socket.set_broadcast(true);
    let _ = socket.set_read_timeout(Some(Duration::from_millis(180)));
    let nonce = random_hex(8);
    let query = serde_json::json!({
        "lilt": LAN_PROTOCOL,
        "type": "discover",
        "nonce": nonce,
    })
    .to_string();
    for target in broadcast_targets() {
        let _ = socket.send_to(query.as_bytes(), target);
    }
    let mut found: Vec<DiscoveredPhone> = Vec::new();
    let deadline = Instant::now() + timeout;
    let mut buffer = [0u8; 2048];
    while Instant::now() < deadline {
        match socket.recv_from(&mut buffer) {
            Ok((size, from)) => {
                let text = String::from_utf8_lossy(&buffer[..size]);
                let Ok(reply) = serde_json::from_str::<DiscoveryReply>(&text) else {
                    continue;
                };
                if reply.lilt != LAN_PROTOCOL
                    || reply.kind != "phone"
                    || reply.protocol != LAN_PROTOCOL
                    || reply.phone_id.trim().is_empty()
                {
                    continue;
                }
                let host = from.ip().to_string();
                if found.iter().any(|phone| phone.phone_id == reply.phone_id) {
                    continue;
                }
                found.push(DiscoveredPhone {
                    phone_id: reply.phone_id,
                    phone_name: if reply.phone_name.trim().is_empty() {
                        "Android".to_owned()
                    } else {
                        reply.phone_name
                    },
                    host,
                    port: if reply.port == 0 {
                        LAN_HTTP_PORT
                    } else {
                        reply.port
                    },
                });
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(_) => break,
        }
    }
    found
}

fn identity_from(config: &Mutex<LanConfig>) -> (String, String) {
    let mut config = config.lock().expect("lan config");
    config.ensure_identity();
    (config.device_id.clone(), config.device_token.clone())
}

fn perform_pair(
    config: &Mutex<LanConfig>,
    phone: &DiscoveredPhone,
    code: &str,
) -> Result<SessionInfo, ConnectFailure> {
    let (device_id, device_token) = identity_from(config);
    let base_url = format!("http://{}:{}", phone.host, phone.port);
    let body = serde_json::json!({
        "protocol": LAN_PROTOCOL,
        "code": code,
        "deviceId": device_id,
        "deviceName": pc_device_name(),
        "deviceToken": device_token,
    });
    let response = api_post_json(
        &api_agent(),
        &format!("{base_url}/v1/pair"),
        None,
        &body,
        Duration::from_secs(8),
    )
    .map_err(|error| ConnectFailure::none(error.message))?;
    let session = read_json::<SessionInfo>(response, 1024 * 1024).map_err(ConnectFailure::none)?;
    if session.phone_id != phone.phone_id {
        return Err(ConnectFailure::none("手机标识与发现结果不一致，请重新查找"));
    }
    if session.session_token.trim().is_empty() || session.phone_id.trim().is_empty() {
        return Err(ConnectFailure::none("手机返回了无效的会话"));
    }
    if let Ok(mut config) = config.lock() {
        let different_phone = config
            .paired
            .as_ref()
            .is_some_and(|old| old.phone_id != session.phone_id);
        if different_phone {
            config.outbox.clear();
        }
        config.paired = Some(PairedPhone {
            phone_id: session.phone_id.clone(),
            phone_name: session.phone_name.clone(),
            host: phone.host.clone(),
            port: phone.port,
        });
        save_config(&config);
    }
    Ok(session)
}

fn attempt_resume(
    config: &Mutex<LanConfig>,
    host: &str,
    port: u16,
) -> Result<SessionInfo, ConnectFailure> {
    let (device_id, device_token) = identity_from(config);
    let body = serde_json::json!({
        "protocol": LAN_PROTOCOL,
        "deviceId": device_id,
        "deviceToken": device_token,
    });
    let base_url = format!("http://{host}:{port}");
    let response = api_post_json(
        &api_agent(),
        &format!("{base_url}/v1/session/resume"),
        None,
        &body,
        Duration::from_secs(8),
    )
    .map_err(|error| ConnectFailure::new(error.message, error.unauthorized))?;
    let session = read_json::<SessionInfo>(response, 1024 * 1024).map_err(ConnectFailure::none)?;
    if let Ok(mut config) = config.lock() {
        if let Some(paired) = config.paired.as_mut() {
            paired.host = host.to_owned();
            paired.port = port;
            paired.phone_name = session.phone_name.clone();
        }
        save_config(&config);
    }
    Ok(session)
}

fn perform_resume(
    config: &Mutex<LanConfig>,
    phone: &PairedPhone,
) -> Result<SessionInfo, ConnectFailure> {
    match attempt_resume(config, &phone.host, phone.port) {
        Ok(session) => Ok(session),
        Err(error) if error.unauthorized => Err(error),
        Err(first_error) => {
            // The phone may have a new LAN address after switching between home
            // Wi-Fi and hotspot. Rediscover and resume by stable phone id.
            let phones = discover_phones(Duration::from_millis(1_600));
            if let Some(found) = phones
                .into_iter()
                .find(|item| item.phone_id == phone.phone_id)
            {
                attempt_resume(config, &found.host, found.port)
            } else {
                Err(ConnectFailure::none(format!(
                    "无法连接手机：{}",
                    first_error.message
                )))
            }
        }
    }
}

fn pc_device_name() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "Windows PC".to_owned())
        .chars()
        .take(64)
        .collect()
}

// ---- background loops ------------------------------------------------------

fn sse_loop(
    tx: Sender<NetEvent>,
    generation: u64,
    base_url: String,
    token: String,
    stop: Arc<AtomicBool>,
) {
    let agent = sse_agent();
    let response = agent
        .get(&format!("{base_url}/v1/events"))
        .set("Authorization", &format!("Bearer {token}"))
        .set("Accept", "text/event-stream")
        .call();
    let response = match response {
        Ok(response) => response,
        Err(error) => {
            if !stop.load(Ordering::Relaxed) {
                let (message, _) = classify_http_error(error, "SSE 连接失败");
                let _ = tx.send(NetEvent::SseEnded {
                    generation,
                    reason: None,
                    error: Some(message),
                });
            }
            return;
        }
    };
    let mut reader = BufReader::new(response.into_reader());
    let mut parser = SseParser::default();
    let mut line = String::new();
    loop {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => {
                if !stop.load(Ordering::Relaxed) {
                    let _ = tx.send(NetEvent::SseEnded {
                        generation,
                        reason: None,
                        error: Some("手机连接已关闭".to_owned()),
                    });
                }
                return;
            }
            Ok(_) => {
                let Some(message) = parser.push_line(&line) else {
                    continue;
                };
                match message.event.as_str() {
                    "ready" => {
                        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&message.data)
                        {
                            let _ = tx.send(NetEvent::SseReady {
                                generation,
                                library_revision: value
                                    .get("libraryRevision")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_owned(),
                                stats_revision: value
                                    .get("statsRevision")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("")
                                    .to_owned(),
                            });
                        }
                    }
                    "library.changed" => {
                        if serde_json::from_str::<serde_json::Value>(&message.data).is_ok() {
                            let _ = tx.send(NetEvent::LibraryChanged { generation });
                        }
                    }
                    "stats.changed" => {
                        if serde_json::from_str::<serde_json::Value>(&message.data).is_ok() {
                            let _ = tx.send(NetEvent::StatsChanged { generation });
                        }
                    }
                    "session.bye" => {
                        let reason = serde_json::from_str::<serde_json::Value>(&message.data)
                            .ok()
                            .and_then(|value| {
                                value
                                    .get("reason")
                                    .and_then(|v| v.as_str())
                                    .map(str::to_owned)
                            });
                        let _ = tx.send(NetEvent::SseEnded {
                            generation,
                            reason,
                            error: None,
                        });
                        return;
                    }
                    _ => {}
                }
            }
            Err(error) => {
                if !stop.load(Ordering::Relaxed) {
                    let _ = tx.send(NetEvent::SseEnded {
                        generation,
                        reason: None,
                        error: Some(format!("与手机的连接中断：{error}")),
                    });
                }
                return;
            }
        }
    }
}

fn sync_loop(
    tx: Sender<NetEvent>,
    generation: u64,
    base_url: String,
    token: String,
    stop: Arc<AtomicBool>,
    config: Arc<Mutex<LanConfig>>,
) {
    let agent = api_agent();
    let mut next_presence = Instant::now();
    let mut next_events = Instant::now() + Duration::from_millis(100);
    let mut presence_failures = 0u32;
    while !stop.load(Ordering::Relaxed) {
        let now = Instant::now();
        if now >= next_presence {
            next_presence = now + SSE_PRESENCE_EVERY;
            match api_post_json(
                &agent,
                &format!("{base_url}/v1/presence"),
                Some(&token),
                &serde_json::json!({}),
                Duration::from_secs(5),
            ) {
                Ok(_) => {
                    presence_failures = 0;
                }
                Err(error) if error.unauthorized => {
                    if !stop.load(Ordering::Relaxed) {
                        let _ = tx.send(NetEvent::PresenceLost {
                            generation,
                            message: "手机会话已失效，正在重新连接".to_owned(),
                        });
                    }
                    return;
                }
                Err(_) => {
                    presence_failures += 1;
                    if presence_failures >= PRESENCE_FAILURE_LIMIT {
                        if !stop.load(Ordering::Relaxed) {
                            let _ = tx.send(NetEvent::PresenceLost {
                                generation,
                                message: "与手机的连接已断开".to_owned(),
                            });
                        }
                        return;
                    }
                }
            }
        }
        if Instant::now() >= next_events {
            let batch = {
                let guard = config.lock().expect("lan config");
                guard.outbox.iter().take(80).cloned().collect::<Vec<_>>()
            };
            if !batch.is_empty() {
                let request = EventsRequest { events: batch };
                match api_post_json(
                    &agent,
                    &format!("{base_url}/v1/playback-events"),
                    Some(&token),
                    &serde_json::to_value(&request).unwrap_or_default(),
                    Duration::from_secs(8),
                ) {
                    Ok(response) => match read_json::<EventsResponse>(response, 2 * 1024 * 1024) {
                        Ok(parsed) => {
                            let _ = tx.send(NetEvent::EventsAck {
                                generation,
                                response: parsed,
                            });
                            next_events = Instant::now() + Duration::from_millis(150);
                        }
                        Err(_) => {
                            next_events = Instant::now() + Duration::from_secs(2);
                        }
                    },
                    Err(error) if error.unauthorized => {
                        if !stop.load(Ordering::Relaxed) {
                            let _ = tx.send(NetEvent::PresenceLost {
                                generation,
                                message: "手机会话已失效，正在重新连接".to_owned(),
                            });
                        }
                        return;
                    }
                    Err(_) => {
                        next_events = Instant::now() + Duration::from_secs(2);
                    }
                }
            } else {
                next_events = Instant::now() + Duration::from_millis(250);
            }
        }
        thread::sleep(Duration::from_millis(120));
    }
}

fn download_thread(
    tx: Sender<NetEvent>,
    generation: u64,
    base_url: String,
    token: String,
    session_stop: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    media_id: u64,
    dest: PathBuf,
    expected_size: u64,
) {
    let result = (|| -> Result<PathBuf, String> {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("无法创建缓存目录 {}: {error}", parent.display()))?;
        }
        let part = dest.with_extension(format!(
            "{}.part-{}",
            dest.extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("audio"),
            &random_hex(4)
        ));
        let response = download_agent()
            .get(&format!("{base_url}/v1/media/{media_id}"))
            .set("Authorization", &format!("Bearer {token}"))
            .call()
            .map_err(|error| api_error_message(error, "读取手机音频失败"))?;
        let total = response
            .header("Content-Length")
            .and_then(|value| value.parse::<u64>().ok())
            .or(if expected_size > 0 {
                Some(expected_size)
            } else {
                None
            });
        let mut reader = response.into_reader();
        let mut file = fs::File::create(&part).map_err(|error| format!("无法写入缓存: {error}"))?;
        let mut received = 0u64;
        let mut last_report = Instant::now();
        let mut buffer = [0u8; 64 * 1024];
        loop {
            if cancel.load(Ordering::Relaxed) || session_stop.load(Ordering::Relaxed) {
                drop(file);
                let _ = fs::remove_file(&part);
                return Err("下载已取消".to_owned());
            }
            let read = reader
                .read(&mut buffer)
                .map_err(|error| format!("读取音频流失败: {error}"))?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read])
                .map_err(|error| format!("写入缓存失败: {error}"))?;
            received += read as u64;
            if last_report.elapsed() >= Duration::from_millis(150) {
                let _ = tx.send(NetEvent::DownloadProgress {
                    generation,
                    media_id,
                    received,
                    total,
                });
                last_report = Instant::now();
            }
        }
        file.flush()
            .map_err(|error| format!("写入缓存失败: {error}"))?;
        drop(file);
        if let Some(total) = total {
            if total > 0 && received != total {
                let _ = fs::remove_file(&part);
                return Err(format!("音频下载不完整（{received}/{total} 字节）"));
            }
        }
        if expected_size > 0 && received != expected_size {
            let _ = fs::remove_file(&part);
            return Err(format!(
                "音频大小与手机曲库不一致（{received}/{expected_size} 字节）"
            ));
        }
        if received == 0 {
            let _ = fs::remove_file(&part);
            return Err("手机返回了空音频文件".to_owned());
        }
        if dest.exists() {
            let _ = fs::remove_file(&dest);
        }
        fs::rename(&part, &dest).map_err(|error| format!("无法保存缓存文件: {error}"))?;
        let _ = tx.send(NetEvent::DownloadProgress {
            generation,
            media_id,
            received,
            total,
        });
        if let Some(dir) = dest.parent() {
            trim_cache_dir(dir, &dest);
        }
        Ok(dest)
    })();
    match result {
        Ok(path) => {
            let _ = tx.send(NetEvent::DownloadDone {
                generation,
                media_id,
                path,
            });
        }
        Err(_) if cancel.load(Ordering::Relaxed) || session_stop.load(Ordering::Relaxed) => {
            // The controller already removed this job; suppress a stale failure
            // so it cannot cancel a newer download of the same song.
        }
        Err(message) => {
            let _ = tx.send(NetEvent::DownloadFailed {
                generation,
                media_id,
                message,
            });
        }
    }
}

fn trim_cache_dir(dir: &Path, keep: &Path) {
    let mut files: Vec<(SystemTime, u64, PathBuf)> = fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let meta = entry.metadata().ok()?;
            if !meta.is_file() || path == keep {
                return None;
            }
            Some((meta.modified().unwrap_or(UNIX_EPOCH), meta.len(), path))
        })
        .collect();
    let mut total: u64 = files.iter().map(|(_, size, _)| *size).sum();
    total = total.saturating_add(fs::metadata(keep).map(|meta| meta.len()).unwrap_or(0));
    if total <= LAN_CACHE_LIMIT_BYTES {
        return;
    }
    files.sort_by_key(|(modified, _, _)| *modified);
    for (_, size, path) in files {
        if total <= LAN_CACHE_LIMIT_BYTES {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_comes_from_display_name_or_mime() {
        let mut song = RemoteSong {
            id: 1,
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            album_id: 0,
            folder: String::new(),
            display_name: "Artist - Title.FLAC".to_owned(),
            duration_ms: 0,
            track: 0,
            year: 0,
            mime: "audio/flac".to_owned(),
            size: 10,
            date_added: 0,
            favorite: false,
            favorite_at: 0,
            play_count: 0,
            last_played_at: 0,
        };
        assert_eq!(infer_extension(&song), "flac");
        song.display_name = "no-extension".to_owned();
        song.mime = "audio/mp4".to_owned();
        assert_eq!(infer_extension(&song), "m4a");
    }

    #[test]
    fn sse_events_use_expected_names() {
        let mut parser = SseParser::default();
        parser.push_line("event: ready");
        parser.push_line("data: {\"libraryRevision\":\"a\"}");
        let message = parser.push_line("").unwrap();
        assert_eq!(message.event, "ready");
        let value: serde_json::Value = serde_json::from_str(&message.data).unwrap();
        assert_eq!(value["libraryRevision"], "a");
    }

    #[test]
    fn hex_helpers_round_trip() {
        let bytes = vec![0u8, 1, 15, 16, 127, 128, 255];
        let encoded = encode_hex(&bytes);
        assert_eq!(encoded, "00010f107f80ff");
        assert_eq!(decode_hex(&encoded), Some(bytes));
        assert_eq!(decode_hex("abc"), None);
        assert_eq!(decode_hex("zz"), None);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn dpapi_round_trips_device_credentials() {
        let secret = b"0123456789abcdef0123456789abcdef";
        let protected = protect_secret(secret).expect("DPAPI protect");
        assert_ne!(protected, secret);
        assert_eq!(unprotect_secret(&protected).as_deref(), Some(&secret[..]));
    }

    #[test]
    #[ignore = "manual end-to-end check against a sharing phone (set LILT_LAN_E2E_CODE; expects adb forward tcp:47823)"]
    fn manual_e2e_against_phone() {
        let code = std::env::var("LILT_LAN_E2E_CODE").expect("LILT_LAN_E2E_CODE");
        let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("lan-e2e-data-{}", std::process::id()));
        let _ = fs::remove_dir_all(&data_dir);
        fs::create_dir_all(&data_dir).expect("create e2e data dir");
        std::env::set_var("LILT_DATA_DIR", &data_dir);
        let info: serde_json::Value = serde_json::from_str(
            &ureq::get("http://127.0.0.1:47823/v1/info")
                .call()
                .expect("phone info")
                .into_string()
                .expect("info body"),
        )
        .expect("info json");
        let phone_id = info["phoneId"].as_str().unwrap().to_owned();
        let mut controller = LanController::new();
        controller.pair(
            DiscoveredPhone {
                phone_id,
                phone_name: info["phoneName"].as_str().unwrap_or("Phone").to_owned(),
                host: "127.0.0.1".to_owned(),
                port: 47823,
            },
            code,
        );
        let deadline = Instant::now() + Duration::from_secs(20);
        let mut library: Option<LibrarySnapshot> = None;
        let mut stats: Option<StatsSnapshot> = None;
        while Instant::now() < deadline && (library.is_none() || stats.is_none()) {
            controller.tick();
            for event in controller.poll() {
                match event {
                    LanEvent::LibraryUpdated(snapshot) => library = Some(snapshot),
                    LanEvent::StatsUpdated(snapshot) => stats = Some(snapshot),
                    _ => {}
                }
            }
            if library.is_none() || stats.is_none() {
                thread::sleep(Duration::from_millis(100));
            }
        }
        let library = library.expect("library snapshot");
        let stats = stats.expect("stats snapshot");
        assert!(!library.songs.is_empty(), "phone library should have songs");
        let song = library
            .songs
            .iter()
            .find(|song| song.size > 0)
            .cloned()
            .expect("downloadable song");
        let baseline_count = stats
            .states
            .iter()
            .find(|state| state.id == song.id)
            .map(|state| state.play_count)
            .unwrap_or(0);
        let baseline_plays = stats
            .history
            .iter()
            .filter(|entry| entry.id == song.id)
            .count();

        controller.request_download(&song, false);
        let mut downloaded: Option<PathBuf> = None;
        let deadline = Instant::now() + Duration::from_secs(30);
        while Instant::now() < deadline && downloaded.is_none() {
            for event in controller.poll() {
                if let LanEvent::DownloadReady { media_id, path } = event {
                    if media_id == song.id {
                        downloaded = Some(path);
                    }
                }
            }
            if downloaded.is_none() {
                thread::sleep(Duration::from_millis(100));
            }
        }
        let path = downloaded.expect("download ready");
        assert_eq!(fs::metadata(&path).unwrap().len(), song.size);

        let now = now_ms();
        controller.queue_event(OutboxEvent::play_started(new_event_id("evt"), song.id, now));
        controller.queue_event(OutboxEvent::play_counted(
            new_event_id("evt"),
            song.id,
            now + 1,
        ));
        controller.queue_event(OutboxEvent::listen(
            new_event_id("chk"),
            new_event_id("play"),
            song.id,
            1_500,
            now + 2,
        ));
        let deadline = Instant::now() + Duration::from_secs(12);
        while Instant::now() < deadline && controller.outbox_count() > 0 {
            controller.tick();
            controller.poll();
            thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(controller.outbox_count(), 0, "stats should be acknowledged");
        let deadline = Instant::now() + Duration::from_secs(8);
        let mut updated_stats: Option<StatsSnapshot> = None;
        while Instant::now() < deadline && updated_stats.is_none() {
            controller.tick();
            for event in controller.poll() {
                if let LanEvent::StatsUpdated(snapshot) = event {
                    updated_stats = Some(snapshot);
                }
            }
            thread::sleep(Duration::from_millis(100));
        }
        let updated = updated_stats.expect("updated stats after ack");
        let count = updated
            .states
            .iter()
            .find(|state| state.id == song.id)
            .map(|state| state.play_count)
            .unwrap_or(0);
        assert_eq!(count, baseline_count + 1);
        let plays = updated
            .history
            .iter()
            .filter(|entry| entry.id == song.id)
            .count();
        assert_eq!(plays, baseline_plays + 1);
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let before: u64 = stats.listen_days.get(&today).copied().unwrap_or(0);
        let after: u64 = updated.listen_days.get(&today).copied().unwrap_or(0);
        assert!(
            after >= before + 1,
            "listening time should grow by at least one second"
        );
        controller.disconnect();
        fs::remove_dir_all(&data_dir).ok();
    }
}
