use crate::model::*;
use lofty::file::{AudioFile, FileType, TaggedFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::{Accessor, ItemKey};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

pub const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "ogg", "opus", "wav", "m4a", "aac", "wma", "aiff", "aif", "alac", "mka",
];

pub fn data_dir() -> PathBuf {
    if let Ok(value) = std::env::var("LILT_DATA_DIR") {
        if !value.trim().is_empty() {
            return PathBuf::from(value);
        }
    }
    if cfg!(windows) {
        if let Some(dir) = std::env::var_os("APPDATA") {
            return PathBuf::from(dir).join("Lilt");
        }
    }
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(dir).join("lilt");
    }
    if let Some(dir) = std::env::var_os("HOME") {
        return PathBuf::from(dir).join(".local/share/lilt");
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("lilt-data")
}

pub fn state_path() -> PathBuf {
    data_dir().join("state.json")
}

pub fn load_state() -> Persisted {
    let path = state_path();
    if let Ok(text) = fs::read_to_string(&path) {
        if let Ok(mut state) = serde_json::from_str::<Persisted>(&text) {
            sanitize_ephemeral_state(&mut state);
            return state;
        }
        let backup = path.with_extension("json.bak");
        let _ = fs::copy(&path, backup);
    }
    Persisted::default()
}

/// The phone-library play queue lives only in memory while the phone is
/// connected. Strip it before writing state, backups or caches so a restart
/// never resurrects unresolvable `lan:` keys.
pub fn sanitize_ephemeral_state(state: &mut Persisted) {
    state
        .queues
        .retain(|queue| queue.id != crate::lan::LAN_QUEUE_ID);
    if state.active_queue == crate::lan::LAN_QUEUE_ID
        || !state
            .queues
            .iter()
            .any(|queue| queue.id == state.active_queue)
    {
        state.active_queue = state.queues.first().map(|queue| queue.id).unwrap_or(0);
    }
}

pub fn save_state(state: &Persisted) -> std::io::Result<()> {
    let mut state = state.clone();
    sanitize_ephemeral_state(&mut state);
    let dir = data_dir();
    fs::create_dir_all(&dir)?;
    let path = state_path();
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(&state).unwrap_or_else(|_| "{}".to_owned());
    {
        let mut file = File::create(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
    }
    if path.exists() {
        let _ = fs::remove_file(&path);
    }
    fs::rename(&tmp, &path)?;
    Ok(())
}

fn library_cache_path() -> PathBuf {
    data_dir().join("library-cache.json")
}

#[derive(Serialize, Deserialize)]
struct LibraryCache {
    version: u32,
    roots: Vec<String>,
    songs: Vec<Song>,
}

fn load_library_cache_at(path: &Path, roots: &[String]) -> Option<Vec<Song>> {
    let text = fs::read_to_string(path).ok()?;
    let cache: LibraryCache = serde_json::from_str(&text).ok()?;
    (cache.version == 1 && cache.roots == roots).then_some(cache.songs)
}

fn save_library_cache_at(path: &Path, roots: &[String], songs: &[Song]) -> bool {
    let cache = LibraryCache {
        version: 1,
        roots: roots.to_vec(),
        songs: songs.to_vec(),
    };
    let Ok(text) = serde_json::to_string(&cache) else {
        return false;
    };
    if let Some(parent) = path.parent() {
        if fs::create_dir_all(parent).is_err() {
            return false;
        }
    }
    let tmp = path.with_extension("json.tmp");
    if fs::write(&tmp, text).is_err() {
        return false;
    }
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path).is_ok()
}

/// Last scanned song metadata for the same library roots. Loading it keeps
/// startup free of an empty-library scan prompt while the background refresh
/// rereads tags and picks up file changes.
pub fn load_library_cache(roots: &[String]) -> Option<Vec<Song>> {
    load_library_cache_at(&library_cache_path(), roots)
}

pub fn save_library_cache(roots: &[String], songs: &[Song]) {
    let _ = save_library_cache_at(&library_cache_path(), roots, songs);
}

pub fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            let lower = e.to_lowercase();
            AUDIO_EXTENSIONS.iter().any(|known| *known == lower)
        })
        .unwrap_or(false)
}

fn is_hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.starts_with('.') || name == "@eaDir")
        .unwrap_or(false)
}

#[derive(Clone, Debug, Default)]
pub struct ScanStats {
    pub files_seen: usize,
    pub songs_found: usize,
    pub skipped: usize,
}

pub fn scan_library<F>(
    roots: &[PathBuf],
    excluded: &[PathBuf],
    included: &[PathBuf],
    only_included: bool,
    settings: &Settings,
    extras: &HashMap<String, SongExtra>,
    mut progress: F,
) -> std::io::Result<(Vec<Song>, ScanStats)>
where
    F: FnMut(usize, &Path),
{
    let mut songs = Vec::new();
    let mut stats = ScanStats::default();
    let mut seen_keys = std::collections::HashSet::new();

    for root in roots {
        // An unavailable root is a failed scan, not an empty library. Keeping
        // that distinction lets the caller retain the previous songs.
        fs::read_dir(root)?;
        let walker = WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_entry(|entry| {
                if entry.depth() == 0 {
                    return true;
                }
                if entry.file_type().is_dir() {
                    if is_hidden(entry.path()) && !settings.scan_hidden {
                        return false;
                    }
                    if excluded.iter().any(|ex| path_under(entry.path(), ex)) {
                        return false;
                    }
                }
                true
            });

        for entry in walker {
            let entry = entry.map_err(std::io::Error::other)?;
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if !is_audio(path) {
                continue;
            }
            if excluded.iter().any(|ex| path_under(path, ex)) {
                stats.skipped += 1;
                continue;
            }
            if only_included {
                if included.is_empty() || !included.iter().any(|inc| path_under(path, inc)) {
                    stats.skipped += 1;
                    continue;
                }
            }
            stats.files_seen += 1;
            progress(stats.files_seen, path);

            let Some(song) = read_song(path, extras) else {
                stats.skipped += 1;
                continue;
            };
            if !settings.scan_small_files
                && settings.min_duration_seconds > 0
                && song.duration < settings.min_duration_seconds as f64
            {
                stats.skipped += 1;
                continue;
            }
            if seen_keys.insert(song.key.clone()) {
                stats.songs_found += 1;
                songs.push(song);
            }
        }
    }

    songs.sort_by(|a, b| {
        pinyin_sort_key(&a.artist)
            .cmp(&pinyin_sort_key(&b.artist))
            .then(pinyin_sort_key(&a.album).cmp(&pinyin_sort_key(&b.album)))
            .then(a.track.cmp(&b.track))
            .then(pinyin_sort_key(&a.title).cmp(&pinyin_sort_key(&b.title)))
    });
    Ok((songs, stats))
}

pub fn read_song(path: &Path, extras: &HashMap<String, SongExtra>) -> Option<Song> {
    let canonical = canonical_clean(path);
    let key = normalize_key(&canonical);
    let meta = fs::metadata(&canonical).ok()?;
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let added = meta
        .created()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(modified);

    let ext = canonical
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_uppercase())
        .unwrap_or_else(|| "AUDIO".to_owned());
    let mut format = ext.clone();

    let mut title = String::new();
    let mut artist = String::new();
    let mut album = String::new();
    let mut album_artist = String::new();
    let mut genre = String::new();
    let mut year = String::new();
    let mut track = 0u32;
    let mut disc = 0u32;
    let mut duration = 0.0f64;
    let mut sample_rate = 0u32;
    let mut channels = 0u8;
    let mut bitrate = 0u32;
    let mut replay_gain: Option<f32> = None;

    let wav_info = if ext == "WAV" {
        read_wav_info(&canonical).unwrap_or_default()
    } else {
        WavInfo::default()
    };

    if let Some(tagged) = read_tagged(&canonical) {
        format = format_label(tagged.file_type(), &ext);
        let props = tagged.properties();
        duration = props.duration().as_secs_f64();
        sample_rate = props.sample_rate().unwrap_or(0);
        channels = props.channels().unwrap_or(0);
        bitrate = props
            .audio_bitrate()
            .or_else(|| props.overall_bitrate())
            .unwrap_or(0);
        for tag in tagged.tags() {
            if title.is_empty() {
                if let Some(value) = tag.title() {
                    title = value.trim().to_owned();
                }
            }
            if artist.is_empty() {
                if let Some(value) = tag.artist() {
                    artist = value.trim().to_owned();
                }
            }
            if album.is_empty() {
                if let Some(value) = tag.album() {
                    album = value.trim().to_owned();
                }
            }
            if genre.is_empty() {
                if let Some(value) = tag.genre() {
                    genre = value.trim().to_owned();
                }
            }
            if year.is_empty() {
                if let Some(value) = tag.year() {
                    year = value.to_string();
                }
            }
            if track == 0 {
                track = tag.track().unwrap_or(0);
            }
            if disc == 0 {
                disc = tag.disk().unwrap_or(0);
            }
            if album_artist.is_empty() {
                if let Some(value) = tag.get_string(&ItemKey::AlbumArtist) {
                    album_artist = value.trim().to_owned();
                }
            }
            if replay_gain.is_none() {
                if let Some(value) = tag.get_string(&ItemKey::ReplayGainTrackGain) {
                    replay_gain = parse_gain(value);
                }
            }
        }
    }

    // Tags that only contain question marks or replacement characters are not
    // usable. Clear them before the WAV and filename fallbacks run.
    if tag_text_is_placeholder(&title) {
        title.clear();
    }
    if tag_text_is_placeholder(&artist) {
        artist.clear();
    }
    if tag_text_is_placeholder(&album) {
        album.clear();
    }
    if tag_text_is_placeholder(&album_artist) {
        album_artist.clear();
    }
    if tag_text_is_placeholder(&genre) {
        genre.clear();
    }

    if wav_info.title.is_some() && title.is_empty() {
        title = wav_info.title.clone().unwrap_or_default();
    }
    if wav_info.artist.is_some() && artist.is_empty() {
        artist = wav_info.artist.clone().unwrap_or_default();
    }
    if wav_info.album.is_some() && album.is_empty() {
        album = wav_info.album.clone().unwrap_or_default();
    }
    if wav_info.genre.is_some() && genre.is_empty() {
        genre = wav_info.genre.clone().unwrap_or_default();
    }
    if wav_info.year.is_some() && year.is_empty() {
        year = wav_info.year.clone().unwrap_or_default();
    }
    if wav_info.track > 0 && track == 0 {
        track = wav_info.track;
    }
    if duration <= 0.0 {
        duration = wav_info.duration;
    }
    if sample_rate == 0 {
        sample_rate = wav_info.sample_rate;
    }
    if channels == 0 {
        channels = wav_info.channels;
    }
    if bitrate == 0 && duration > 0.0 {
        bitrate = ((meta.len() as f64 * 8.0 / duration / 1000.0) as u32).max(1);
    }

    let stem = canonical
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled");
    let guess = guess_from_file_stem(stem);
    if track == 0 {
        track = guess.track;
    }
    let title_is_placeholder = title.trim().is_empty()
        || title.trim().eq_ignore_ascii_case("untitled")
        || title.trim().eq_ignore_ascii_case("<unknown>")
        || title.trim().eq_ignore_ascii_case(stem.trim());
    if title_is_placeholder {
        title = guess.title;
    }
    let artist_is_placeholder = artist.trim().is_empty()
        || artist.trim().eq_ignore_ascii_case("unknown artist")
        || artist.trim().eq_ignore_ascii_case("<unknown>");
    if artist_is_placeholder {
        artist = guess.artist.unwrap_or_else(|| "Unknown artist".to_owned());
    }
    if album.is_empty() {
        album = canonical
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown album")
            .to_owned();
    }

    let extra = extras.get(&key).cloned().unwrap_or_default();
    let mut song = Song {
        key,
        path: canonical,
        title,
        artist,
        album,
        album_artist,
        genre,
        year,
        track,
        disc,
        duration,
        sample_rate,
        channels,
        bitrate,
        format,
        size: meta.len(),
        modified,
        added,
        favorite: false,
        favorite_at: 0,
        play_count: 0,
        last_played: None,
        last_position: 0.0,
        lyrics_source: LyricsSource::Local,
        lyrics_provider: String::new(),
        lyrics_autofetch: true,
        lyrics_override: None,
        cover_path: None,
        replay_gain,
        bookmarks: Vec::new(),
    };
    song.apply_extra(&extra);
    Some(song)
}

fn parse_gain(text: &str) -> Option<f32> {
    let cleaned = text
        .trim()
        .trim_end_matches("dB")
        .trim_end_matches("db")
        .trim();
    cleaned.parse::<f32>().ok()
}

#[derive(Clone, Debug, Default, PartialEq)]
struct FilenameGuess {
    track: u32,
    title: String,
    artist: Option<String>,
}

/// Some taggers write literal `?` characters or U+FFFD replacement characters
/// instead of the intended text. Treat those fields as missing so the filename
/// and folder fallbacks can supply something readable.
fn tag_text_is_placeholder(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return true;
    }
    let mut total = 0usize;
    let mut bad = 0usize;
    for ch in trimmed.chars() {
        if ch.is_whitespace() {
            continue;
        }
        total += 1;
        if ch == '?' || ch == '\u{FFFD}' {
            bad += 1;
        }
    }
    total == 0 || bad == total || bad * 3 >= total * 2
}

/// Split a file stem into an optional track number, title and artist. Only used
/// when the embedded tags are missing, so a conservative guess is better than
/// showing the whole filename as the title.
fn guess_from_file_stem(stem: &str) -> FilenameGuess {
    let (track, rest) = strip_track_prefix(stem);
    let (artist, title) = split_artist_title(&rest);
    let title = if title.trim().is_empty() {
        clean_file_title(stem)
    } else {
        title
    };
    FilenameGuess {
        track,
        title: if title.trim().is_empty() {
            "Untitled".to_owned()
        } else {
            title
        },
        artist,
    }
}

fn strip_track_prefix(stem: &str) -> (u32, String) {
    let trimmed = stem.trim_start();
    if trimmed.is_empty() {
        return (0, stem.to_owned());
    }
    let bracket = trimmed.starts_with('(');
    let body = if bracket { &trimmed[1..] } else { trimmed };
    let digit_count = body.chars().take_while(|ch| ch.is_ascii_digit()).count();
    if digit_count == 0 || digit_count > 3 {
        return (0, stem.to_owned());
    }
    let digits = &body[..digit_count];
    if bracket {
        if !body[digit_count..].starts_with(')') {
            return (0, stem.to_owned());
        }
        let rest = body[digit_count + 1..]
            .trim_start_matches(|ch: char| ch.is_whitespace())
            .to_owned();
        if rest.is_empty() {
            return (0, stem.to_owned());
        }
        return (digits.parse().unwrap_or(0), rest);
    }
    let after = &body[digit_count..];
    let Some(first) = after.chars().next() else {
        return (0, stem.to_owned());
    };
    let punctuation = matches!(first, '-' | '.' | '_' | ')' | ']' | '、');
    let whitespace = first.is_whitespace();
    if !punctuation && !whitespace {
        return (0, stem.to_owned());
    }
    // `7 Rings` and `1984` are titles, not track numbers. A space-only
    // separator is accepted only for zero-padded numbers such as `01 Song`.
    if whitespace && !digits.starts_with('0') {
        return (0, stem.to_owned());
    }
    let rest = after
        .trim_start_matches(|ch: char| {
            ch.is_whitespace() || matches!(ch, '-' | '.' | '_' | ')' | ']' | '、')
        })
        .to_owned();
    if rest.is_empty() {
        (0, stem.to_owned())
    } else {
        (digits.parse().unwrap_or(0), rest)
    }
}

fn split_artist_title(text: &str) -> (Option<String>, String) {
    let text = clean_file_title(text);
    let mut best: Option<(usize, usize)> = None;
    for separator in [" - ", " – ", " — ", " － "] {
        if let Some(index) = text.find(separator) {
            if best.is_none_or(|(best_index, _)| index < best_index) {
                best = Some((index, separator.len()));
            }
        }
    }
    if let Some((index, separator_len)) = best {
        let artist = valid_artist(&text[..index]);
        let title = clean_file_title(&text[index + separator_len..]);
        if let (Some(artist), false) = (artist, title.is_empty()) {
            return (Some(artist), title);
        }
    }
    // No spaced separator: accept the first dash that leaves a usable artist.
    for (index, ch) in text
        .char_indices()
        .filter(|(_, ch)| matches!(ch, '-' | '–' | '—' | '－'))
    {
        let artist = valid_artist(&text[..index]);
        let title = clean_file_title(&text[index + ch.len_utf8()..]);
        if let (Some(artist), false) = (artist, title.is_empty()) {
            return (Some(artist), title);
        }
    }
    (None, text)
}

fn valid_artist(text: &str) -> Option<String> {
    let artist = clean_file_title(text)
        .trim_matches(|ch: char| ch.is_whitespace() || matches!(ch, '-' | '–' | '—' | '－'))
        .to_owned();
    if artist.is_empty() || artist.chars().all(|ch| ch.is_ascii_digit()) {
        None
    } else {
        Some(artist)
    }
}

fn clean_file_title(text: &str) -> String {
    let mut out = text.replace('_', " ").trim().to_owned();
    while out.contains("  ") {
        out = out.replace("  ", " ");
    }
    out
}

#[derive(Clone, Debug, Default)]
struct WavInfo {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    genre: Option<String>,
    year: Option<String>,
    track: u32,
    duration: f64,
    sample_rate: u32,
    channels: u8,
    data_len: u32,
    byte_rate: u32,
    block_align: u16,
}

fn read_wav_info(path: &Path) -> Option<WavInfo> {
    let mut file = File::open(path).ok()?;
    let mut header = [0u8; 12];
    file.read_exact(&mut header).ok()?;
    if &header[0..4] != b"RIFF" || &header[8..12] != b"WAVE" {
        return None;
    }
    let mut info = WavInfo::default();
    let mut fmt_set = false;
    loop {
        let mut chunk_header = [0u8; 8];
        if file.read_exact(&mut chunk_header).is_err() {
            break;
        }
        let id = &chunk_header[0..4];
        let size = u32::from_le_bytes([
            chunk_header[4],
            chunk_header[5],
            chunk_header[6],
            chunk_header[7],
        ]);
        let start = file.stream_position().ok()?;
        if id == b"fmt " {
            let mut fmt = vec![0u8; size.min(64) as usize];
            file.read_exact(&mut fmt).ok()?;
            if fmt.len() >= 16 {
                info.channels = u16::from_le_bytes([fmt[2], fmt[3]]) as u8;
                info.sample_rate = u32::from_le_bytes([fmt[4], fmt[5], fmt[6], fmt[7]]);
                info.byte_rate = u32::from_le_bytes([fmt[8], fmt[9], fmt[10], fmt[11]]);
                info.block_align = u16::from_le_bytes([fmt[12], fmt[13]]);
                fmt_set = true;
            }
            file.seek(SeekFrom::Start(start + size as u64 + (size % 2) as u64))
                .ok()?;
        } else if id == b"LIST" {
            let mut list_type = [0u8; 4];
            if size >= 4 {
                file.read_exact(&mut list_type).ok()?;
                if &list_type == b"INFO" {
                    let mut remaining = size - 4;
                    while remaining >= 8 {
                        let mut sub_header = [0u8; 8];
                        file.read_exact(&mut sub_header).ok()?;
                        let sub_id = &sub_header[0..4];
                        let sub_size = u32::from_le_bytes([
                            sub_header[4],
                            sub_header[5],
                            sub_header[6],
                            sub_header[7],
                        ]);
                        let mut data = vec![0u8; sub_size.min(remaining) as usize];
                        file.read_exact(&mut data).ok()?;
                        let text = String::from_utf8_lossy(&data)
                            .trim_end_matches('\0')
                            .trim()
                            .to_owned();
                        if !text.is_empty() {
                            match sub_id {
                                b"INAM" => info.title = Some(text),
                                b"IART" => info.artist = Some(text),
                                b"IPRD" => info.album = Some(text),
                                b"IGNR" => info.genre = Some(text),
                                b"ICRD" => info.year = Some(text),
                                b"ITRK" => info.track = text.parse().unwrap_or(0),
                                _ => {}
                            }
                        }
                        let consumed = 8 + sub_size + (sub_size % 2);
                        remaining = remaining.saturating_sub(consumed);
                        let _ =
                            file.seek(SeekFrom::Start(start + 4 + (size - 4 - remaining) as u64));
                    }
                } else {
                    file.seek(SeekFrom::Start(start + size as u64 + (size % 2) as u64))
                        .ok()?;
                }
            }
        } else if id == b"data" {
            info.data_len = size;
            if fmt_set && info.byte_rate > 0 {
                info.duration = size as f64 / info.byte_rate as f64;
            } else if fmt_set && info.sample_rate > 0 && info.block_align > 0 {
                info.duration = size as f64 / (info.sample_rate as f64 * info.block_align as f64);
            }
            file.seek(SeekFrom::Start(start + size as u64 + (size % 2) as u64))
                .ok()?;
        } else {
            if size == 0 {
                break;
            }
            file.seek(SeekFrom::Start(start + size as u64 + (size % 2) as u64))
                .ok()?;
        }
    }
    Some(info)
}

pub fn read_cover(path: &Path) -> Option<Vec<u8>> {
    let tagged = read_tagged(path)?;
    for tag in tagged.tags() {
        if let Some(picture) = tag.pictures().first() {
            return Some(picture.data().to_vec());
        }
    }
    None
}

pub fn read_embedded_lyrics(path: &Path) -> Option<String> {
    let tagged = read_tagged(path)?;
    for tag in tagged.tags() {
        if let Some(text) = tag.get_string(&ItemKey::Lyrics) {
            if !text.trim().is_empty() {
                return Some(text.to_owned());
            }
        }
    }
    None
}

/// Opens a local file by sniffing its header, not just its extension. Some
/// libraries contain M4A audio saved as `.mp3`; the extension-only probe would
/// treat those as MPEG and report no duration at all.
fn read_tagged(path: &Path) -> Option<TaggedFile> {
    if let Ok(probe) = Probe::open(path) {
        if let Ok(probe) = probe.guess_file_type() {
            if let Ok(tagged) = probe.read() {
                return Some(tagged);
            }
        }
    }
    // Fall back to the extension-driven probe for containers whose header the
    // sniffer does not recognise.
    Probe::open(path).ok()?.read().ok()
}

fn format_label(file_type: FileType, extension: &str) -> String {
    match file_type {
        FileType::Aac => "AAC".to_owned(),
        FileType::Aiff => "AIFF".to_owned(),
        FileType::Ape => "APE".to_owned(),
        FileType::Flac => "FLAC".to_owned(),
        FileType::Mpeg => "MP3".to_owned(),
        FileType::Mp4 => "M4A".to_owned(),
        FileType::Mpc => "MPC".to_owned(),
        FileType::Opus => "OPUS".to_owned(),
        FileType::Speex => "SPEEX".to_owned(),
        FileType::Vorbis => "OGG".to_owned(),
        FileType::Wav => "WAV".to_owned(),
        FileType::WavPack => "WV".to_owned(),
        FileType::Custom(name) => name.to_uppercase(),
        _ => extension.to_uppercase(),
    }
}

pub fn lyrics_dir(song_path: &Path) -> PathBuf {
    song_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("Lyrics")
}

pub fn sidecar_lyrics_path(song_path: &Path) -> PathBuf {
    let stem = song_path
        .file_stem()
        .unwrap_or_else(|| std::ffi::OsStr::new("lyrics"));
    lyrics_dir(song_path).join(stem).with_extension("lrc")
}

/// The pre-Lyrics-folder location, kept readable so existing sidecars keep
/// working until the user moves them into the Lyrics folder.
pub fn legacy_sidecar_lyrics_path(song_path: &Path) -> PathBuf {
    song_path.with_extension("lrc")
}

pub fn load_lyrics(song: &Song) -> Option<String> {
    if let Some(text) = &song.lyrics_override {
        if !text.trim().is_empty() {
            return Some(text.clone());
        }
    }
    if let Some(text) = read_embedded_lyrics(&song.path) {
        return Some(text);
    }
    let sidecar = sidecar_lyrics_path(&song.path);
    if let Ok(text) = fs::read_to_string(&sidecar) {
        if !text.trim().is_empty() {
            return Some(text);
        }
    }
    let legacy = legacy_sidecar_lyrics_path(&song.path);
    if legacy != sidecar {
        if let Ok(text) = fs::read_to_string(legacy) {
            if !text.trim().is_empty() {
                return Some(text);
            }
        }
    }
    None
}

pub fn save_lyrics(song: &Song, text: &str) -> std::io::Result<()> {
    let path = sidecar_lyrics_path(&song.path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = File::create(path)?;
    file.write_all(text.as_bytes())?;
    Ok(())
}

pub fn remove_lyrics(song: &Song) -> std::io::Result<()> {
    let sidecar = sidecar_lyrics_path(&song.path);
    let legacy = legacy_sidecar_lyrics_path(&song.path);
    let mut first_error = None;
    for path in [&sidecar, &legacy] {
        if path == &legacy && legacy == sidecar {
            continue;
        }
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => first_error = Some(error),
        }
    }
    match first_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// Original text of a lyric entry; the translation, when present, follows the
/// first newline. Used to hide translations without changing stored lyrics.
pub fn lyric_original(line: &str) -> &str {
    line.split_once('\n')
        .map(|(original, _)| original)
        .unwrap_or(line)
}

/// Short display form for lyric files that ship a pure-music placeholder line.
pub const INSTRUMENTAL_LYRIC_TEXT: &str = "纯音乐，请欣赏";

/// Matches the full-line placeholder some lyric files use for instrumentals,
/// ignoring punctuation and whitespace so comma/period variants all match.
pub fn is_instrumental_lyric_placeholder(value: &str) -> bool {
    let key: String = value.chars().filter(|ch| ch.is_alphanumeric()).collect();
    matches!(
        key.as_str(),
        "此歌曲为没有填词的纯音乐请您欣赏"
            | "此歌曲为没有填词的纯音乐请欣赏"
            | "此歌曲是没有填词的纯音乐请您欣赏"
            | "此歌曲是没有填词的纯音乐请欣赏"
            | "此歌曲为纯音乐请您欣赏"
            | "此歌曲为纯音乐请欣赏"
            | "这歌曲为没有填词的纯音乐请您欣赏"
            | "这首歌为没有填词的纯音乐请您欣赏"
            | "这首歌是没有填词的纯音乐请您欣赏"
            | "这首歌为纯音乐请您欣赏"
            | "这首歌是纯音乐请您欣赏"
            | "本歌曲为没有填词的纯音乐请您欣赏"
            | "本歌曲为纯音乐请您欣赏"
            | "这是一首没有填词的纯音乐请您欣赏"
            | "这是没有填词的纯音乐请您欣赏"
            | "纯音乐请您欣赏"
            | "纯音乐请欣赏"
            | "此歌曲為沒有填詞的純音樂請您欣賞"
            | "純音樂請您欣賞"
            | "純音樂請欣賞"
    )
}

pub fn parse_lrc(text: &str) -> Vec<(f64, String)> {
    let mut lines: Vec<(f64, String)> = Vec::new();
    for raw in text.lines() {
        let mut rest = raw.trim();
        if rest.is_empty() {
            continue;
        }
        let mut times = Vec::new();
        while rest.starts_with('[') {
            let Some(end) = rest.find(']') else { break };
            let tag = &rest[1..end];
            rest = rest[end + 1..].trim_start();
            if let Some((min, sec)) = tag.split_once(':') {
                let min = min.trim().parse::<f64>().unwrap_or(-1.0);
                let sec = sec.trim().replace(',', ".");
                let sec = sec.parse::<f64>().unwrap_or(-1.0);
                if min >= 0.0 && sec >= 0.0 {
                    times.push(min * 60.0 + sec);
                }
            }
        }
        let line = rest.trim();
        if line.is_empty() {
            continue;
        }
        let line = if is_instrumental_lyric_placeholder(line) {
            INSTRUMENTAL_LYRIC_TEXT
        } else {
            line
        };
        if times.is_empty() {
            times.push(0.0);
        }
        // A `// …` line is the translation of the original line sharing its
        // timestamp. Fold it into that line so the player can render it as one
        // bilingual entry and the highlight/seek logic stays line-based.
        if let Some(translation) = line.strip_prefix("//").map(str::trim) {
            if !translation.is_empty() {
                let mut attached = false;
                if times.len() == 1 {
                    if let Some(entry) = lines
                        .iter_mut()
                        .rev()
                        .find(|(time, _)| (time - times[0]).abs() <= 0.15)
                    {
                        if !entry.1.contains('\n') {
                            entry.1.push('\n');
                            entry.1.push_str(translation);
                            attached = true;
                        }
                    }
                }
                if attached {
                    continue;
                }
                for time in times {
                    lines.push((time, translation.to_owned()));
                }
                continue;
            }
        }
        for time in times {
            lines.push((time, line.to_owned()));
        }
    }
    lines.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    lines
}

/// Largest per-song lyric shift accepted from the UI, in milliseconds.
pub const LYRICS_OFFSET_LIMIT_MS: i64 = 60_000;

pub fn clamp_lyrics_offset(offset_ms: i64) -> i64 {
    offset_ms.clamp(-LYRICS_OFFSET_LIMIT_MS, LYRICS_OFFSET_LIMIT_MS)
}

/// Position used to pick the highlighted line. A positive offset delays the
/// lyrics, so line `t` lights up at `t + offset`.
pub fn lyrics_position(position: f64, offset_ms: i64) -> f64 {
    (position - offset_ms as f64 / 1000.0).max(0.0)
}

/// Song position to seek to when the user clicks a lyric line.
pub fn lyrics_seek_time(line_time: f64, offset_ms: i64) -> f64 {
    (line_time + offset_ms as f64 / 1000.0).max(0.0)
}

/// Fraction of one lyric line that has already been sung, from 0 to 1.
///
/// LRC only carries line timestamps, so this is a continuous wipe between this
/// line and the next non-empty one. Very long instrumental gaps are capped at
/// eight seconds so the line does not crawl for half a minute.
pub fn lyric_line_progress(
    lyrics: &[(f64, String)],
    index: usize,
    position: f64,
    offset_ms: i64,
) -> f32 {
    let Some((start, line)) = lyrics.get(index) else {
        return 0.0;
    };
    if line.trim().is_empty() {
        return 0.0;
    }
    let timed = lyrics.iter().any(|(time, _)| *time > 0.0);
    if !timed {
        return 1.0;
    }
    let adjusted = lyrics_position(position, offset_ms);
    let next = lyrics
        .iter()
        .skip(index + 1)
        .find(|(_, line)| !line.trim().is_empty())
        .map(|(time, _)| *time);
    let span = next.unwrap_or(*start + 6.0);
    let span = (span - start).clamp(0.5, 8.0);
    ((adjusted - start) / span).clamp(0.0, 1.0) as f32
}

pub fn export_m3u(path: &Path, songs: &[Song]) -> std::io::Result<()> {
    let file = File::create(path)?;
    let mut out = BufWriter::new(file);
    writeln!(out, "#EXTM3U")?;
    for song in songs {
        writeln!(
            out,
            "#EXTINF:{},{} - {}",
            song.duration.round() as i64,
            song.display_artist(),
            song.display_title()
        )?;
        writeln!(out, "{}", song.path.to_string_lossy())?;
    }
    out.flush()
}

pub fn parse_m3u(path: &Path) -> Vec<PathBuf> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let base = path.parent().unwrap_or(Path::new(""));
    let mut paths = Vec::new();
    for raw in text.lines() {
        let mut line = raw.trim().trim_start_matches('\u{feff}').trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("file://") {
            line = rest;
            #[cfg(windows)]
            {
                line = line.trim_start_matches('/');
            }
        }
        let candidate = PathBuf::from(line);
        let resolved = if candidate.is_absolute() {
            candidate
        } else {
            base.join(candidate)
        };
        let canonical = resolved.canonicalize().unwrap_or(resolved);
        paths.push(canonical);
    }
    paths
}

pub fn export_csv(path: &Path, songs: &[Song]) -> std::io::Result<()> {
    let file = File::create(path)?;
    let mut out = BufWriter::new(file);
    writeln!(
        out,
        "title,artist,album,genre,year,plays,last_played,duration_seconds,format,path"
    )?;
    for song in songs {
        writeln!(
            out,
            "{},{},{},{},{},{},{},{:.1},{},{}",
            csv_escape(song.display_title()),
            csv_escape(song.display_artist()),
            csv_escape(song.display_album()),
            csv_escape(&song.genre),
            csv_escape(&song.year),
            song.play_count,
            song.last_played.unwrap_or(0),
            song.duration,
            song.format,
            csv_escape(&song.path.to_string_lossy())
        )?;
    }
    out.flush()
}

fn csv_escape(text: &str) -> String {
    if text.contains([',', '"', '\n']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

pub fn bundled_demo_dir() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Starter Music"));
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("demo_library"));
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("Starter Music"));
            candidates.push(dir.join("../Starter Music"));
            candidates.push(dir.join("../../Starter Music"));
            candidates.push(dir.join("demo_library"));
            candidates.push(dir.join("../demo_library"));
            candidates.push(dir.join("../../demo_library"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("Starter Music"));
        candidates.push(cwd.join("demo_library"));
    }
    for candidate in candidates {
        if candidate.is_dir() && candidate.join("Aurora Drift").is_dir() {
            return Some(canonical_clean(&candidate));
        }
    }
    None
}

pub fn ensure_starter_library(state: &mut Persisted) -> PathBuf {
    let bundled = bundled_demo_dir();
    let dir = if let Some(bundled) = &bundled {
        bundled.clone()
    } else {
        let dir = data_dir().join("Starter Music");
        let _ = fs::create_dir_all(&dir);
        generate_starter_library(&dir);
        let _ = fs::write(dir.join(".lilt_starter_v1"), b"Lilt starter library\n");
        dir
    };
    if state.library_roots.is_empty() {
        state
            .library_roots
            .push(canonical_clean(&dir).to_string_lossy().to_string());
    }
    state.starter_library = true;
    state.first_run = false;
    canonical_clean(&dir)
}

struct TrackSpec {
    album: &'static str,
    artist: &'static str,
    title: &'static str,
    genre: &'static str,
    year: &'static str,
    track: u32,
    seconds: f32,
    root: f32,
}

fn starter_tracks() -> Vec<TrackSpec> {
    vec![
        TrackSpec {
            album: "Aurora Drift",
            artist: "Lumen Field",
            title: "Glass Horizon",
            genre: "Ambient",
            year: "2021",
            track: 1,
            seconds: 48.0,
            root: 174.61,
        },
        TrackSpec {
            album: "Aurora Drift",
            artist: "Lumen Field",
            title: "Soft Static",
            genre: "Ambient",
            year: "2021",
            track: 2,
            seconds: 52.0,
            root: 196.0,
        },
        TrackSpec {
            album: "Aurora Drift",
            artist: "Lumen Field",
            title: "Northlight",
            genre: "Ambient",
            year: "2021",
            track: 3,
            seconds: 44.0,
            root: 220.0,
        },
        TrackSpec {
            album: "Paper Satellites",
            artist: "Mira Vale",
            title: "Slow Orbit",
            genre: "Dream pop",
            year: "2023",
            track: 1,
            seconds: 51.0,
            root: 146.83,
        },
        TrackSpec {
            album: "Paper Satellites",
            artist: "Mira Vale",
            title: "Paper Sky",
            genre: "Dream pop",
            year: "2023",
            track: 2,
            seconds: 46.0,
            root: 164.81,
        },
        TrackSpec {
            album: "Paper Satellites",
            artist: "Mira Vale",
            title: "Cloudline",
            genre: "Dream pop",
            year: "2023",
            track: 3,
            seconds: 49.0,
            root: 174.61,
        },
        TrackSpec {
            album: "Night Transit",
            artist: "Low Meridian",
            title: "Last Train",
            genre: "Electronic",
            year: "2022",
            track: 1,
            seconds: 55.0,
            root: 110.0,
        },
        TrackSpec {
            album: "Night Transit",
            artist: "Low Meridian",
            title: "Platform Four",
            genre: "Electronic",
            year: "2022",
            track: 2,
            seconds: 47.0,
            root: 130.81,
        },
        TrackSpec {
            album: "Field Notes",
            artist: "Sable Coast",
            title: "Moss & Morning",
            genre: "Folk",
            year: "2024",
            track: 1,
            seconds: 42.0,
            root: 196.0,
        },
        TrackSpec {
            album: "Field Notes",
            artist: "Sable Coast",
            title: "Quiet Engine",
            genre: "Folk",
            year: "2024",
            track: 2,
            seconds: 45.0,
            root: 220.0,
        },
    ]
}

pub fn generate_starter_library(dir: &Path) {
    let tracks = starter_tracks();
    for spec in &tracks {
        let album_dir = dir.join(spec.album);
        let _ = fs::create_dir_all(&album_dir);
        let filename = format!("{:02} - {}.wav", spec.track, spec.title);
        let path = album_dir.join(filename);
        if path.exists() {
            continue;
        }
        let samples = synthesize(spec);
        let _ = write_wav(&path, &samples, 16000, &spec);
    }
    let lrc = "The window hums a quiet tone\nA room of light, a world our own\n\
               The city softens into blue\nAnd every hour leads to you\n\n\
               Glass horizon, open wide\nNothing here needs to hide\n\
               A steady pulse beneath the floor\nA little less, a little more\n\n\
               Morning gathers at the edge\nA promise kept, a quiet pledge\n";
    let lyrics_dir = dir.join("Aurora Drift").join("Lyrics");
    let _ = fs::create_dir_all(&lyrics_dir);
    let _ = fs::write(lyrics_dir.join("01 - Glass Horizon.lrc"), lrc);
    let readme = "Lilt starter library\n\nThese ten short instrumental pieces are generated locally so the player has something to scan and play on first launch. Replace this folder with your own music in Settings.\n";
    let _ = fs::write(dir.join("ABOUT.txt"), readme);
}

fn synthesize(spec: &TrackSpec) -> Vec<i16> {
    let rate = 16000u32;
    let total = (spec.seconds * rate as f32) as usize;
    let mut samples = Vec::with_capacity(total);
    let root = spec.root as f32;
    let chord = [1.0f32, 1.25, 1.5, 2.0];
    let beat = 0.62f32;
    let arp = [0usize, 1, 2, 3, 2, 1, 2, 3];
    let mut noise_state: u32 = 0x9e37_79b9 ^ (spec.track * 7919);
    for i in 0..total {
        let t = i as f32 / rate as f32;
        let beat_index = (t / beat) as usize;
        let beat_t = t - beat_index as f32 * beat;
        let note = arp[beat_index % arp.len()];
        let freq = root * chord[note] * 2.0;
        let env = (beat_t / 0.06).min(1.0) * (-3.2 * beat_t).exp();
        let pad = (std::f32::consts::TAU * root * 0.5 * t).sin() * 0.10
            + (std::f32::consts::TAU * root * 0.75 * t + 0.4).sin() * 0.05;
        let lead = (std::f32::consts::TAU * freq * t).sin() * 0.17
            + (std::f32::consts::TAU * freq * 2.003 * t).sin() * 0.045;
        noise_state = noise_state
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let noise = ((noise_state >> 8) as f32 / 16_777_216.0 - 0.5) * 0.006;
        let fade_in = (t / 1.2).min(1.0);
        let fade_out = ((spec.seconds - t) / 2.0).clamp(0.0, 1.0);
        let value = (pad + lead * env + noise) * fade_in * fade_out * 0.9;
        let sample = (value.clamp(-1.0, 1.0) * 26_000.0) as i16;
        samples.push(sample);
    }
    samples
}

fn write_wav(
    path: &Path,
    samples: &[i16],
    sample_rate: u32,
    spec: &TrackSpec,
) -> std::io::Result<()> {
    let data_len = (samples.len() * 2) as u32;
    let mut info = Vec::new();
    push_info(&mut info, b"INAM", spec.title);
    push_info(&mut info, b"IART", spec.artist);
    push_info(&mut info, b"IPRD", spec.album);
    push_info(&mut info, b"IGNR", spec.genre);
    push_info(&mut info, b"ICRD", spec.year);
    push_info(&mut info, b"ITRK", &spec.track.to_string());
    let mut list = Vec::new();
    list.extend_from_slice(b"INFO");
    list.extend_from_slice(&info);
    let list_len = list.len() as u32;

    let riff_len = 4 + (8 + 16) + (8 + list_len) + (8 + data_len);
    let mut file = File::create(path)?;
    file.write_all(b"RIFF")?;
    file.write_all(&riff_len.to_le_bytes())?;
    file.write_all(b"WAVE")?;
    file.write_all(b"fmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?;
    file.write_all(&sample_rate.to_le_bytes())?;
    file.write_all(&(sample_rate * 2).to_le_bytes())?;
    file.write_all(&2u16.to_le_bytes())?;
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"LIST")?;
    file.write_all(&list_len.to_le_bytes())?;
    file.write_all(&list)?;
    file.write_all(b"data")?;
    file.write_all(&data_len.to_le_bytes())?;
    let mut buf = Vec::with_capacity(samples.len() * 2);
    for sample in samples {
        buf.extend_from_slice(&sample.to_le_bytes());
    }
    file.write_all(&buf)?;
    Ok(())
}

fn push_info(out: &mut Vec<u8>, id: &[u8; 4], value: &str) {
    let data = value.as_bytes();
    out.extend_from_slice(id);
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(data);
    if data.len() % 2 == 1 {
        out.push(0);
    }
}

pub fn unique_path_name(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let mut candidate = dir.join(format!("{stem}.{ext}"));
    let mut index = 2;
    while candidate.exists() {
        candidate = dir.join(format!("{stem} {index}.{ext}"));
        index += 1;
    }
    candidate
}

pub fn open_writer(path: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_distinguishes_empty_and_unavailable_roots() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("lilt-scan-empty-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let (songs, stats) = scan_library(
            &[dir.clone()],
            &[],
            &[],
            false,
            &Settings::default(),
            &HashMap::new(),
            |_, _| {},
        )
        .unwrap();
        assert!(songs.is_empty());
        assert_eq!(stats.files_seen, 0);
        let missing = dir.join("unavailable");
        assert!(scan_library(
            &[missing],
            &[],
            &[],
            false,
            &Settings::default(),
            &HashMap::new(),
            |_, _| {},
        )
        .is_err());
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn library_cache_round_trips_scanned_songs() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("lilt-cache-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("tone.m4a");
        fs::copy(source, dir.join("tone.m4a")).unwrap();
        let roots = vec![dir.to_string_lossy().to_string()];
        let (mut songs, _) = scan_library(
            &[dir.clone()],
            &[],
            &[],
            false,
            &Settings::default(),
            &HashMap::new(),
            |_, _| {},
        )
        .unwrap();
        songs[0].favorite = true;
        let path = dir.join("cache/library-cache.json");
        assert!(save_library_cache_at(&path, &roots, &songs));
        let loaded = load_library_cache_at(&path, &roots).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].key, songs[0].key);
        assert!(loaded[0].favorite);
        assert!(load_library_cache_at(&path, &["other".to_owned()]).is_none());
        fs::write(&path, "{broken").unwrap();
        assert!(load_library_cache_at(&path, &roots).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn lrc_timestamps_are_parsed() {
        let lines = parse_lrc("[00:12.50]Hello\n[00:20.00]World\n[ar:Someone]\n");
        assert_eq!(lines.len(), 2);
        assert!((lines[0].0 - 12.5).abs() < 0.01);
        assert_eq!(lines[1].1, "World");
    }

    #[test]
    fn lrc_instrumental_placeholders_use_short_display_text() {
        for raw in [
            "此歌曲为没有填词的纯音乐，请您欣赏",
            "此歌曲为没有填词的纯音乐请您欣赏",
            "此歌曲为没有填词的纯音乐，请您欣赏。",
            "此歌曲为纯音乐，请您欣赏",
            "纯音乐，请欣赏",
            "纯音乐，请您欣赏",
        ] {
            let lines = parse_lrc(&format!("[00:00.00]{raw}"));
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].1, INSTRUMENTAL_LYRIC_TEXT, "raw: {raw}");
        }
        let plain = parse_lrc("此歌曲为没有填词的纯音乐请您欣赏");
        assert_eq!(plain.len(), 1);
        assert_eq!(plain[0].1, INSTRUMENTAL_LYRIC_TEXT);
        let normal = parse_lrc("[00:01.00]纯音乐很动人，请欣赏这段旋律");
        assert_eq!(normal[0].1, "纯音乐很动人，请欣赏这段旋律");
    }

    #[test]
    fn lrc_translation_lines_fold_into_the_original() {
        let lines = parse_lrc("[00:09.48]Hello\n[00:09.48]// 你好\n[00:11.00]World");
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].1, "Hello\n你好");
        assert_eq!(lyric_original(&lines[0].1), "Hello");
        assert_eq!(lines[1].1, "World");
    }

    #[test]
    fn lyrics_offsets_shift_highlight_and_seek() {
        // A line tagged at 10 s lights up at 10 s with no offset.
        assert!((lyrics_position(10.0, 0) - 10.0).abs() < 0.001);
        assert!((lyrics_seek_time(10.0, 0) - 10.0).abs() < 0.001);
        // Positive offsets delay the lyrics by that much.
        assert!((lyrics_position(10.0, 500) - 9.5).abs() < 0.001);
        assert!((lyrics_seek_time(10.0, 500) - 10.5).abs() < 0.001);
        // Negative offsets advance them.
        assert!((lyrics_position(10.0, -500) - 10.5).abs() < 0.001);
        assert!((lyrics_seek_time(10.0, -500) - 9.5).abs() < 0.001);
    }

    #[test]
    fn lyrics_offsets_clamp_and_never_go_negative() {
        assert_eq!(clamp_lyrics_offset(90_000), 60_000);
        assert_eq!(clamp_lyrics_offset(-90_000), -60_000);
        assert_eq!(clamp_lyrics_offset(250), 250);
        assert_eq!(lyrics_position(1.0, 5_000), 0.0);
        assert_eq!(lyrics_seek_time(1.0, -5_000), 0.0);
    }

    #[test]
    fn content_probe_reads_mislabelled_m4a() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("lilt-m4a-test-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join("tone.m4a");
        let target = dir.join("mislabelled.mp3");
        std::fs::copy(&source, &target).unwrap();
        let song = read_song(&target, &HashMap::new()).expect("m4a should be readable");
        assert!(song.duration > 1.9);
        assert_eq!(song.format, "M4A");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn m3u_round_trip_keeps_order() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("lilt-test-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let files = ["a.mp3", "b.flac", "c.ogg"];
        for name in files {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let m3u = dir.join("list.m3u");
        let text = "#EXTM3U\n#EXTINF:12,Artist - A\n a.mp3\n#EXTINF:13,Artist - B\nb.flac\n#EXTINF:14,Artist - C\nc.ogg\n"
            .replace("\n a", "\na");
        std::fs::write(&m3u, text).unwrap();
        let paths = parse_m3u(&m3u);
        let names: Vec<String> = paths
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["a.mp3", "b.flac", "c.ogg"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lyrics_sidecar_lives_in_lyrics_subfolder() {
        let song = PathBuf::from("Music").join("Album").join("Song.mp3");
        assert_eq!(
            sidecar_lyrics_path(&song),
            PathBuf::from("Music")
                .join("Album")
                .join("Lyrics")
                .join("Song.lrc")
        );
        assert_eq!(
            legacy_sidecar_lyrics_path(&song),
            PathBuf::from("Music").join("Album").join("Song.lrc")
        );
    }

    #[test]
    fn lyrics_save_load_and_remove_use_the_lyrics_folder() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("lilt-lyrics-folder-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Song.mp3");
        std::fs::write(&path, b"x").unwrap();
        let mut song = read_song(&path, &HashMap::new()).expect("fallback song");
        song.lyrics_override = None;

        let new_path = dir.join("Lyrics").join("Song.lrc");
        let legacy_path = dir.join("Song.lrc");

        // The old same-folder sidecar is still readable, and loading it does
        // not create or move anything.
        std::fs::write(&legacy_path, "[00:01.00]old").unwrap();
        assert_eq!(load_lyrics(&song).as_deref(), Some("[00:01.00]old"));
        assert!(!new_path.exists());

        // New saves go into Lyrics/ and do not touch the old file.
        save_lyrics(&song, "[00:02.00]new").unwrap();
        assert_eq!(std::fs::read_to_string(&new_path).unwrap(), "[00:02.00]new");
        assert_eq!(
            std::fs::read_to_string(&legacy_path).unwrap(),
            "[00:01.00]old"
        );
        assert_eq!(load_lyrics(&song).as_deref(), Some("[00:02.00]new"));

        // Deleting lyrics clears both locations, otherwise the legacy file
        // would make the lyrics reappear on the next load.
        remove_lyrics(&song).unwrap();
        assert!(!new_path.exists());
        assert!(!legacy_path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn placeholder_tag_text_is_detected() {
        assert!(tag_text_is_placeholder(""));
        assert!(tag_text_is_placeholder("   "));
        assert!(tag_text_is_placeholder("???"));
        assert!(tag_text_is_placeholder("??"));
        assert!(tag_text_is_placeholder("??? ???"));
        assert!(tag_text_is_placeholder("\u{FFFD}\u{FFFD}\u{FFFD}"));
        assert!(tag_text_is_placeholder(
            "\u{0421}\u{FFFD}\u{FFFD}\u{FFFD}\u{01BC}\u{FFFD}\u{FFFD}\u{FFFD}"
        ));
        assert!(!tag_text_is_placeholder("What??"));
        assert!(!tag_text_is_placeholder("\u{4EC0}\u{4E48}??"));
        assert!(!tag_text_is_placeholder(
            "\u{B9D0}\u{D574} \u{BF50}\u{D574} (\u{8BF4}\u{8BF4}\u{770B}\u{5427})"
        ));
        assert!(!tag_text_is_placeholder("\u{68A6}\u{4E4B}\u{96E8}"));
    }

    #[test]
    fn filename_guesses_split_cjk_artist_and_title() {
        let guess = guess_from_file_stem("\u{8A00}\u{548C} - \u{68A6}\u{4E4B}\u{96E8}");
        assert_eq!(guess.title, "\u{68A6}\u{4E4B}\u{96E8}");
        assert_eq!(guess.artist.as_deref(), Some("\u{8A00}\u{548C}"));
    }

    #[test]
    fn filename_guesses_split_artist_and_title() {
        assert_eq!(
            guess_from_file_stem("03 - Glass Horizon"),
            FilenameGuess {
                track: 3,
                title: "Glass Horizon".to_owned(),
                artist: None,
            }
        );
        assert_eq!(
            guess_from_file_stem("周杰伦 - 晴天"),
            FilenameGuess {
                track: 0,
                title: "晴天".to_owned(),
                artist: Some("周杰伦".to_owned()),
            }
        );
        assert_eq!(
            guess_from_file_stem("01. 周杰伦 - 晴天"),
            FilenameGuess {
                track: 1,
                title: "晴天".to_owned(),
                artist: Some("周杰伦".to_owned()),
            }
        );
        assert_eq!(
            guess_from_file_stem("Aimer-After Rain"),
            FilenameGuess {
                track: 0,
                title: "After Rain".to_owned(),
                artist: Some("Aimer".to_owned()),
            }
        );
        assert_eq!(
            guess_from_file_stem("All Time Low - Time-Bomb"),
            FilenameGuess {
                track: 0,
                title: "Time-Bomb".to_owned(),
                artist: Some("All Time Low".to_owned()),
            }
        );
        assert_eq!(
            guess_from_file_stem("AC-DC - Back in Black"),
            FilenameGuess {
                track: 0,
                title: "Back in Black".to_owned(),
                artist: Some("AC-DC".to_owned()),
            }
        );
        assert_eq!(
            guess_from_file_stem("Artist – En Dash"),
            FilenameGuess {
                track: 0,
                title: "En Dash".to_owned(),
                artist: Some("Artist".to_owned()),
            }
        );
        assert_eq!(
            guess_from_file_stem("7 Rings"),
            FilenameGuess {
                track: 0,
                title: "7 Rings".to_owned(),
                artist: None,
            }
        );
        assert_eq!(
            guess_from_file_stem("1984"),
            FilenameGuess {
                track: 0,
                title: "1984".to_owned(),
                artist: None,
            }
        );
        assert_eq!(
            guess_from_file_stem("01 Song"),
            FilenameGuess {
                track: 1,
                title: "Song".to_owned(),
                artist: None,
            }
        );
        assert_eq!(
            guess_from_file_stem("(01) Song"),
            FilenameGuess {
                track: 1,
                title: "Song".to_owned(),
                artist: None,
            }
        );
        assert_eq!(
            guess_from_file_stem("忘记时间_20200523220957"),
            FilenameGuess {
                track: 0,
                title: "忘记时间 20200523220957".to_owned(),
                artist: None,
            }
        );
    }

    #[test]
    fn read_song_uses_filename_fallback_without_tags() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("lilt-filename-test-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("Aimer-After Rain.mp3");
        std::fs::write(&path, b"x").unwrap();
        let song = read_song(&path, &HashMap::new()).expect("fallback song");
        assert_eq!(song.title, "After Rain");
        assert_eq!(song.artist, "Aimer");
        assert_eq!(
            song.album,
            dir.file_name().unwrap().to_string_lossy().to_string()
        );
        assert_eq!(song.track, 0);

        let key = normalize_key(&canonical_clean(&path));
        let mut extras = HashMap::new();
        extras.insert(
            key,
            SongExtra {
                title: Some("Manual title".to_owned()),
                artist: Some("Manual artist".to_owned()),
                ..SongExtra::default()
            },
        );
        let song = read_song(&path, &extras).expect("manual override song");
        assert_eq!(song.title, "Manual title");
        assert_eq!(song.artist, "Manual artist");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
