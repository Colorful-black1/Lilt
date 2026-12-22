//! Background file-system watch for the desktop library.
//!
//! The library only scans folders the user added. Watching those roots lets a
//! dropped-in album appear without a manual rescan while keeping tag reads and
//! rule checks inside the existing scanner.

use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};

#[derive(Debug)]
pub enum WatchNotice {
    Paths(Vec<PathBuf>),
    /// The watcher overflowed or failed and the library should be rescanned.
    Rescan,
}

pub struct LibraryWatcher {
    _watcher: RecommendedWatcher,
    roots: Vec<PathBuf>,
    rx: Receiver<WatchNotice>,
}

impl LibraryWatcher {
    pub fn start(roots: &[PathBuf], ctx: &egui::Context) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let repaint = ctx.clone();
        let mut watcher = notify::recommended_watcher(move |result: notify::Result<Event>| {
            let notice = match result {
                Ok(event) if event.need_rescan() => Some(WatchNotice::Rescan),
                Ok(event) if matches!(event.kind, EventKind::Access(_)) => None,
                Ok(event) => Some(WatchNotice::Paths(
                    event.paths.into_iter().map(normalize_event_path).collect(),
                )),
                Err(_) => Some(WatchNotice::Rescan),
            };
            if let Some(notice) = notice {
                if tx.send(notice).is_ok() {
                    // Wake the UI thread so its debounce timer starts even
                    // while playback and the rest of the app are idle.
                    repaint.request_repaint();
                }
            }
        })
        .map_err(|error| error.to_string())?;
        for root in roots {
            watcher
                .watch(root, RecursiveMode::Recursive)
                .map_err(|error| format!("{}: {error}", root.display()))?;
        }
        Ok(Self {
            _watcher: watcher,
            roots: roots.to_vec(),
            rx,
        })
    }

    pub fn watches(&self, roots: &[PathBuf]) -> bool {
        self.roots == roots
    }

    pub fn drain(&self) -> Vec<WatchNotice> {
        let mut notices = Vec::new();
        while let Ok(notice) = self.rx.try_recv() {
            notices.push(notice);
        }
        notices
    }
}

fn normalize_event_path(path: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        let text = path.to_string_lossy();
        if let Some(rest) = text.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    path
}

/// True when a watch event can change which songs belong to the library.
///
/// Audio extensions cover added, changed and removed tracks. Directories and
/// old prefixes of known songs cover a folder rename or removal that takes
/// its tracks with it. Unrelated files in a broad music root are ignored.
pub fn paths_affect_library(paths: &[PathBuf], song_paths: &[PathBuf]) -> bool {
    paths.iter().any(|path| {
        crate::library::is_audio(path)
            || path.is_dir()
            || song_paths.iter().any(|song| song.starts_with(path))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(values: &[&str]) -> Vec<PathBuf> {
        values.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn audio_files_trigger_refresh() {
        let songs = paths(&["music/album/old.mp3"]);
        assert!(paths_affect_library(
            &paths(&["music/album/new.flac"]),
            &songs
        ));
        assert!(paths_affect_library(
            &paths(&["music/album/old.mp3"]),
            &songs
        ));
    }

    #[test]
    fn unrelated_files_are_ignored() {
        let songs = paths(&["music/album/old.mp3"]);
        assert!(!paths_affect_library(
            &paths(&["music/album/notes.txt"]),
            &songs
        ));
        assert!(!paths_affect_library(
            &paths(&["music/album/cover.jpg"]),
            &songs
        ));
    }

    #[test]
    fn removed_directory_with_known_songs_triggers_refresh() {
        let songs = paths(&["music/album/track.mp3"]);
        assert!(paths_affect_library(&paths(&["music/album"]), &songs));
        assert!(!paths_affect_library(&paths(&["music/empty"]), &songs));
    }

    #[test]
    fn watcher_reports_a_new_audio_file() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!(
                "lilt-watch-test-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
        std::fs::create_dir_all(&dir).unwrap();
        let ctx = egui::Context::default();
        let watcher = LibraryWatcher::start(&[dir.clone()], &ctx).unwrap();
        let added = dir.join("new.mp3");
        std::fs::write(&added, b"not really audio").unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        let mut seen = false;
        while std::time::Instant::now() < deadline {
            seen = watcher.drain().iter().any(|notice| match notice {
                WatchNotice::Paths(event_paths) => event_paths
                    .iter()
                    .any(|path| path.file_name() == Some(std::ffi::OsStr::new("new.mp3"))),
                WatchNotice::Rescan => false,
            });
            if seen {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        drop(watcher);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(seen, "watcher did not report the new audio file");
    }
}
