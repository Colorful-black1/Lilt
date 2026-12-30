# Lilt

Lilt is a local-first music player built with Rust, egui/eframe and Rodio. Audio playback,
scanning and user data always stay on this device. Online lyrics are optional: they send
only the track title, artist, album and duration to LRCLIB, NetEase or QQ Music, and
can be turned off there. The player never uploads audio files, paths or
listening history. It is a desktop reconstruction of the Musicolet feature set requested
for this workspace; it does not use the target's code, name, icon, fonts, audio,
screenshots or text.

## Theme packs

Settings -> General -> Appearance offers six skins:

- **Lilt Classic** keeps the existing Light / Dark / Black / Day-Night / System modes and
  the five accent colours.
- **Teyvat / 提瓦特** (Genshin-inspired parchment), **New Eridu / 新艾利都** (ZZZ-inspired black/yellow hazard),
  **Neon** (glass and magenta), and **Soft** (paper, sage, generous whitespace) carry their
  own fixed palettes and density.
- **My Wallpaper** copies a chosen image into `%APPDATA%\Lilt\themes\`, derives a palette
  from it and paints it across the whole window. `Clear` removes it and returns the app to
  the Soft pack, so the window never keeps a wallpaper shell with no wallpaper. The image
  is painted once in the background layer for the entire client area and every surface
  washes over it — caption bar, top bar, navigation column, page padding and player bar —
  so the wallpaper is one continuous picture instead of a card framed by dark bars. The
  page-content wash is heavier than the chrome wash so rows and lyrics keep their
  contrast on a busy photograph.

> The 提瓦特 (Teyvat) and 新艾利都 (New Eridu) packs are independent visual
> interpretations inspired by HoYoverse's *Genshin Impact* and *Zenless Zone
> Zero*. They contain no original game assets; all related names and trademarks
> belong to HoYoverse. See `NOTICE.md` for the full attribution.

All packs share the same layout and controls; only colour, shape, density and the skin
decoration change. The shared tokens are documented in `docs/ui-themes/`.

The main window is borderless and paints its own caption bar: a compact app mark and
wordmark on the left, themed minimise / maximise / close buttons on the right, drag to
move and double-click to maximise. The caption surface follows each pack (parchment and
gold for Teyvat, hazard tape for New Eridu, a neon gradient for NEON, quiet paper for
Soft, a translucent wash over the wallpaper for Custom), so no native white Windows title
bar sits above the themed UI.

## Run

```
cargo run --release
```

Build only:

```
cargo build
```

Release builds use the Windows GUI subsystem, so double-clicking `lilt.exe` does not open
a terminal. For diagnostics, enable **Settings → Data → Developer → Developer mode**; Lilt opens a
separate `Lilt developer console` window that tails `developer.log`. Closing that window
does not stop playback, and logs live in the data folder below. Online lyric lookup
requests, results and errors are logged there; the log is appended rather than cleared
when developer mode is re-enabled. Command-line flags such as
`--list-audio` still print to the terminal they are launched from.

Screenshot mode (starts without stealing focus, draws 120 frames, writes a PNG and exits):

```
cargo run -- --screenshot shots/now.png
```

List the sound outputs and see which one is the system default:

```
cargo run -- --list-audio
```

Optional size for layout checks:

```
cargo run -- --screenshot shots/720.png --size 720x1280
```

For a settings-page check, `LILT_PAGE=settings` opens Settings first;
`LILT_SETTINGS_TAB=about` (or `library`, `lyrics`, `desktop`, `data`) selects a
category, and `LILT_SETTINGS_SCROLL=1050` still starts the scroll area at an
offset (used by the screenshots in `checks/`). For lyric checks,
`LILT_START_PAGE=now`, `LILT_LYRICS=1`,
`LILT_LYRICS_OFFSET=500` and `LILT_PAUSE_AFTER_SEEK=1` open the now-playing page with the
lyrics tab selected at a fixed position with an offset applied. For tray and hotkey checks,
`LILT_DESKTOP_LOG=<file>` appends native action lines (tray click, tray menu, hotkey,
show/hide) to that file without enabling the developer console. The desktop companion
windows can be opened without touching saved settings with `LILT_DESKTOP_LYRICS=1`,
`LILT_DESKTOP_LYRICS_LOCKED=1` and `LILT_MINI_PLAYER=1`. Transition screenshots
can switch page or open the player at a chosen frame with
`LILT_NAVIGATE_PAGE=albums|songs|artists|settings|folders|now` and
`LILT_NAVIGATE_FRAME=119` (debug builds only), which captures the page-content fade or
player entrance mid-flight. `LILT_ADD_TO_PLAYLIST=1` opens the multi-select
add-to-playlist dialog at the same frame for screenshot checks, and
`LILT_LYRICS_VERSIONS=1` opens the lyrics version picker (use
`LILT_SCREENSHOT_WAIT` to let the online search finish).

## Performance diagnostics

Run with `LILT_PERF=1` to log one summary line per second (average fps, logic
ms/frame and UI ms/frame) to the terminal and, when developer mode is on,
`developer.log`. The now-playing page only requests display-rate frames while
playback, an entrance/drag or a page transition is active; paused pages stay
idle. Release builds use thin LTO to keep egui layout/tessellation hot paths
fast.

## First launch

Lilt ships a small **starter library** of ten original instrumental WAV files with real
RIFF-INFO tags and one `.lrc` file in a `Lyrics` subfolder. They are scanned like any
other folder. If the bundled folder is unavailable, the same pieces are generated
locally in the data folder. Add your own folder from **Settings → Library → Add
folder**; the program then scans it directly.

## No sound?

Windows sometimes sends a program to an output that is not the one you are listening to
(for example an HDMI monitor with no speakers). Open **Settings → General → Sound output**,
pick the speakers or headphones, and press **Test**; a short confirmation tone plays on
that output. You can also list the outputs from a terminal:

```
lilt --list-audio
```

The line marked `(system default)` is the current default. Lilt remembers the chosen
output in its local state file. If the tone is still silent, check the Windows volume
mixer for `lilt.exe` and the hardware volume of the selected device.

Data lives in:

- Windows: `%APPDATA%\Lilt\state.json`
- macOS/Linux: the platform data directory under `Lilt` / `lilt`

Set `LILT_DATA_DIR` to use a different data folder.

## What is included in this round

- Real folder scanning (mp3/flac/ogg/opus/wav/m4a/aac and more), hierarchical folder
  browsing, breadcrumbs, exclude/include rules, hidden-folder and scan-on-start options,
  manual rescan with progress, and a silent background refresh on startup. Library folders
  are watched for added, changed, renamed or removed audio files, so new songs appear
  without a manual rescan; the last scan snapshot is shown immediately while the refresh
  runs.
- **Filename tag fallback.** When a file has no title or artist tag, a filename such as
  `周杰伦 - 晴天`, `Aimer-After Rain`, `01. Artist - Title` or `(02) Artist-Title` is split
  into artist and title for display. Leading track numbers are only removed when they look
  like a track prefix, so `7 Rings` and `1984` stay titles. Real embedded tags and user tag
  edits always win; no audio file is modified.
- Playback through a local Symphonia decoder with content-aware probing, so M4A/MP4
  files play even when they use a `.mp3` name and damaged files report an error instead
  of closing the player; pause/resume, seek, next/previous (10-second replay
  rule; skipping while paused starts the new track playing), gapless preload, repeat
  off/all/one, shuffle (a fixed precomputed order: current song first, every other queue
  song shuffled once, with previous/next walking the same order), volume, 0.50–3.00× speed
  with a one-tap reset to 1.00×,
  ReplayGain tag application, the target's 0–4000 ms play/pause volume fades (250 ms
  steps) with its own quadratic curves, and a sleep timer with custom hours/minutes, N
  songs, the five-entry histories, "wait until the song ends" and "fade out the last song".
- **FIFO Play next.** Choosing **Play next** appends the song to the end of the pending
  block behind the current track instead of pushing it to the front, so several
  successive choices play in the order they were added before the normal queue resumes.
  Shuffle stays suspended until the whole inserted block has been reached, then resumes
  for the remaining queue.
- **Playback and window restore.** Shuffle and repeat are saved with the playback
  settings, so they survive a restart along with the active queue, song, position,
  volume and speed. The main window size/position, desktop-lyrics geometry and
  mini-player position are remembered too. Sleep timers, A-B loops and
  stop-after-this-song are intentionally one-shot and are not restored.
- **Fixed transport bar.** The bottom bar uses a fixed three-column layout: the
  transport group stays at the window centre and previous/next align with play
  regardless of the song title length. The mini bar and the full player transport share
  `widgets::transport_controls`, including the same 44 px play/pause button, so the
  two surfaces keep identical button weight, hit area and screen-bottom baseline. One
  playback-mode button cycles in-order → repeat-all → repeat-one → shuffle, so the four
  modes are mutually exclusive and the icon always describes what happens at the end of
  the queue (the same single control as the Android app). The independent shuffle and
  repeat toggles are gone from every transport. The bar's trailing slot is a working
  favourite heart; the full player already shows the heart beside the cover, so it keeps
  a symmetric empty slot there and the play button stays centred. The full
  player reserves extra vertical paint room around that row, and the timed seek row does
  the same for its thumb, so hover and focus glows keep their round top and bottom edges
  instead of being clipped by the row rectangles.
- **Lyrics-first now-playing page.** The overlay uses two columns: cover and song facts on
  the left, a large lyric sheet on the right, and a full-width seek row with a three-column
  transport bar along the bottom. Below roughly 840 px of content width it becomes a single
  column instead: a compact 88–104 px cover header with the title, artist and quick actions,
  then the lyric sheet across the full width, with the same seek row and centred transport.
  Cover, lyrics and transport float directly on the
  full-window theme backdrop: there are no panel fills, card shadows, divider strokes or
  top rules between them. The play/pause row is anchored to the same screen-bottom baseline
  as the persistent mini player, so the button neither shifts nor clips when switching
  surfaces. Dragging the seek row shows a time bubble and
  the filled part uses the theme accent. Quick actions sit at the two outer edges while
  the playback-mode, previous, play/pause and next buttons stay exactly centred; medium
  windows use short labels and the narrowest windows use icons, so no control is clipped. Maximized
  windows expand the content instead of leaving side bars, and the left cover group is
  vertically balanced. The current line follows playback, is kept in the middle, and has a
  short accent underline. The active line also fills from left to right with the accent
  colour as it is sung; clicking any timed line seeks to it. Lyric colours follow the
  active pack: the active line fills toward its accent, while played and unplayed lines use
  quieter and stronger tints of its ink. The desktop-lyric colour overrides apply only to the
  floating desktop overlay, so a warm-white desktop colour cannot erase unplayed lines on
  the light Genshin and Soft backdrops. Maximized windows expand the player content
  instead of leaving side bars; the left cover column grows up to 700 px and its cover,
  title, metadata and spectrum scale with it, so a 2560 px window does not leave a
  small-window-sized cover floating in empty space. The **Details** tab keeps Up
  next and the file card. The **Queue** button opens the play queue as a right-side drawer
  docked above the player bar. It slides in, scrolls to the current track, and closes from
  its X, Escape or a click outside; the list page uses the same drawer.
- **Immersive player motion and real spectrum.** The player background now takes its
  palette from the embedded cover (with a generated fallback), cross-fades when the song
  changes and drifts slowly behind the lyrics. The cover has a 1.8 % breathing scale only
  while playing and settles when paused; the play/pause icon morphs, lyric lines ease into
  their emphasis, and the current line keeps the same playback clock. Page changes use a
  200 ms page-content fade-in without a full-screen scrim, and the player enters with a
  320 ms opacity/12 px rise from the page underneath. Both deliberately avoid a bright
  overlay wash, which used to flash near-white when changing pages in a light theme.
  Opening the full player from the mini player shows the main window at its saved bounds
  immediately; the old 260 ms native `SetWindowPos` tween re-laid out the whole player on
  every frame and made the transition stutter. The full player also wears the selected theme pack:
  parchment and gold rules for Teyvat, hazard strips and hard edges for New Eridu,
  purple glass and aurora for Neon, a quiet white page for Soft, and the wallpaper
  palette for Custom. An uploaded wallpaper is retained in settings but is rendered
  only while the Custom pack is active; switching to another pack restores that
  pack's own player surface. **Settings → General → Audio → Audio visualizer** draws a
  theme-coloured filament spectrum measured from the decoded left channel (a
  1024-sample Hann-windowed FFT mapped to 64 logarithmic bands, published at
  roughly 40 Hz). Instead of wide chart bars or a card frame, it draws 56–120
  centre-mirrored hairline filaments with fixed per-filament height texture,
  soft glow and small peak sparks, submitted as two batched meshes. The
  low-bass bands also drive the cover halo and background pulse. It stays off
  the paint thread and respects the Windows reduced-animation setting. The compact persistent player bar carries
  a 2–3 px seek line along its top edge: click or drag it to seek, with a live
  `current / total` bubble while dragging, so the mini player no longer needs the full
  player page for a jump. See
  `../../docs/ui-motion-system.md` for the tokens.
- **Clearer chrome and faster lists.** The top bar's theme control is a skin picker that
  names the active pack and lists all six skins plus the five Classic light/dark modes, so a
  named pack can no longer be "changed" by a button that only cycled Classic modes. The A-Z
  rail is drawn only for title, filename, artist and album sorts, and its letters come from
  the active sort field, so a click always lands near the letter you picked. Song tables are
  virtualised with `ScrollArea::show_rows` (fixed header, only visible rows painted), which
  keeps an 800+ track library scrolling smoothly. Windows narrower than about 980 px get a
  volume button that opens a slider popup instead of losing the inline slider entirely, and
  long queue/playlist lists inside dialogs scroll while their buttons stay on screen.
  Secondary text tokens were raised to at least 4.5:1 contrast on every skin, and the
  play/pause one-shot expanding ring is gone (press scale and icon morph remain).
- **Add to playlist.** The player toolbar and every song row open a multi-select
  “Add to playlist” dialog with a favourites row, a create-and-add field, cover
  thumbnails and per-playlist song counts. Playlist detail adds **Add songs**,
  which searches the library, lists only tracks not already in the set and
  applies the batch when confirmed. The same batch can be added to several
  playlists at once; duplicates are ignored. The playlists page keeps rename,
  delete, reorder and M3U import/export.
- **Deleting songs.** Every song-row menu and the now-playing action row open a
  confirmation dialog with an optional **Also delete local file** checkbox. Left unchecked,
  the confirmation button reads **Remove**: the song leaves the library and all playlist and
  queue references while the file stays on disk, and its key is persisted so automatic
  scans and watched-folder refreshes skip it. Checked, the button reads **Delete** and the
  audio file is permanently deleted (no recycle bin); deleting the current track stops
  playback and advances to the next queue item. A failed file delete leaves the library
  untouched and reports the error. **Settings → Data → Removed songs** shows the removed
  count with a **Restore** action that clears the list and rescans; PC backups include the
  removed-song list.
- **Pinyin-aware sorting and grouped settings.** Song, album, artist, folder and search
  lists collate Chinese names by pinyin; the A-Z rail uses the pinyin initial. The folder
  page has the same sort menu as the song list, with title/artist/album/duration/date/
  plays/last-played/track/filename and ascending or descending order. Settings is grouped
  into General, Library, Lyrics, Desktop, Data and About categories.
- Up to 20 named queues with unique names, no duplicates, remembered positions, loading
  from a playlist, M3U export, and the target's Replace/Merge policy for same-name
  creation (Replace is the default).
- **Favourites, listening stats and leaderboard.** The sidebar has a dedicated
  **Favorites** page (favourites are no longer a filter on the Songs page). The
  **Leaderboard** page replaces the old Most Played label, keeps play-count ordering
  and CSV export, and opens with today, this week and all-time listening time in
  auto, minutes or hours. Both pages keep multi-select, queue, playlist and tag
  actions.
- Playlists with M3U import/export and move up/down, recent and history views,
  bookmarks/notes, tag editing (including batch), lyrics from embedded tags /
  `Lyrics` folder / editor, and live search across songs, albums, artists, folders
  and playlists.
- **Quark netdisk links (optional).** The link icon beside the top search bar opens
  a **Quark netdisk links** dialog. **Search in browser** opens gequbao's browser
  search (`/search-fallback`); after opening a song page there, right-clicking
  「下载歌曲」 and pasting its link (`/dp/...`) back into the dialog decodes the
  Quark share URL locally with Base64 (direct `https://pan.quark.cn/s/...` links
  also work). `/music/{id}` page URLs prompt for the `/dp/` download link rather
  than fetching pages. The app itself makes **zero network requests** for this
  feature; the card offers **Copy link**, optional **Copy code** and **Open**.
- **Online lyrics (optional).** When a track starts without lyrics, Lilt queries
  NetEase Cloud Music first, then QQ Music and finally LRCLIB in the background.
  Matches are written to a `Lyrics` subfolder beside the audio. The best-ranked recording is applied
  automatically; when several distinct recordings exist, the best match is still
  shown immediately, the source label reads `N versions`, and **Lyrics search**
  opens a provider-wide keyword search for switching. The search dialog shows at
  most 10 ranked versions, skips results without lyrics and previews the first
  playable one. Fetched text is
  converted from Traditional to Simplified Chinese by default, and NetEase/QQ
  translations are stored as `//` lines and shown under each line on the
  now-playing page and in desktop lyrics. Desktop lyrics follow the applied and
  switched version immediately.
  Settings has a master switch, a preferred-source
  selector, simplified/translation switches and a cache clear button.
- **Locate current song / back to top.** Every song table shows a floating pair at the
  bottom-right that appears while you scroll, lingers about five seconds after scrolling
  stops, then fades out; scroll again to bring it back. The upper button scrolls the list
  to the top, the lower scrolls the playing row into view. The now-playing overlay keeps
  its own Locate action.
- **A-B loop.** In the now-playing panel, press **A-B loop** once to set A, again to set B
  and once more (or **Clear A-B**) to stop. Playback returns to A when it reaches B; seeking
  outside the range or changing track clears the markers. The same panel shows both times.
- **Stop after this song.** The now-playing panel has a one-shot **Stop after this song**
  button. It drops an already queued gapless track, pauses when the current song ends and
  keeps the queue in place; pressing prev/next or starting another context cancels it.
- **Phone library over local Wi-Fi or phone hotspot.** The Android app can share its
  read-only library to this PC from **Settings → Connect to computer → Start sharing**.
  The PC discovers the phone on the same LAN and pairs with the 6-digit matching code shown
  on the phone; the phone then displays the
  paired computer and the PC stores a trusted-device credential so later sessions only
  need the phone to start sharing again. A single SSE long connection carries library and
  statistics change notifications plus heartbeats, while ordinary HTTP requests fetch
  snapshots, covers, saved lyrics and whole audio files into a 1 GB LRU cache under the
  app data folder; the current and next songs are prefetched and played through the
  normal local audio engine, EQ, spectrum and gapless pipeline. Phone-library songs live
  in a runtime-only queue that is never written to `state.json`, backups or the saved
  queues page. Covers and lyrics come from the phone (its saved lyrics stay read-only);
  playlist, favorite, tag-edit and delete controls are hidden for remote songs and local
  queues never mix with the phone queue. Playback statistics are authoritative on the
  phone: `play_started` and `play_counted` events (the latter uses the phone's play-count
  threshold) are deduplicated by event id and retried from a persistent outbox, while
  listening time is sent as cumulative millisecond checkpoints per play instance so even
  a 1–2 second listen is credited, with sub-second remainders carried across tracks on
  the phone. Reconnects use `POST /v1/session/resume`, exponential backoff and a fresh LAN
  discovery; stopping sharing leaves already cached tracks playable and keeps unsynced
  statistics for the next connection. Pairing credentials and the outbox live in
  `lan.json` (the device token is DPAPI-protected for the current Windows user),
  the cache in `lan-cache/`, separate from library state and backups. No
  account, internet relay, Webhook or PC listening port is involved; QR camera scanning is
  intentionally left as an optional future addition (the 6-digit code is the supported
  pairing path).
- **Duplicate songs.** **Settings → Library → Duplicate songs** groups tracks with the same
  normalised title and artist and a length within two seconds (case, spaces and punctuation
  are ignored). Each group puts the highest-bitrate, then largest copy first and marks it
  **KEEP**, with format, bitrate, size, duration and full path for every copy. Play or open
  the containing folder from the dialog. Detection only reports; audio files are never
  deleted or renamed.
- **Missing-file re-linking.** Playlists keep entries whose file disappears instead of
  silently dropping them. **Settings → Library** shows the missing count and opens a list
  with the old path and the playlists, queues, favourite, lyrics and bookmarks that point at
  it. Choose **Locate…** and pick the moved file inside a library folder; Lilt moves the song
  state to the new key, refreshes the library immediately and rewrites playlist/queue
  references.
- **Local backup & restore.** **Settings → Data → Backup & restore** exports one versioned JSON
  file with playlists, queues, favourites, play counts, listening time, last positions,
  bookmarks, lyrics and offsets, tag overrides, EQ profiles, recent searches and settings.
  Restore validates
  the app, format and platform, stops playback, replaces the user data, saves the state and
  rescans the library. Audio files and the scanned index are never copied into the backup;
  playlists whose files are gone keep their keys so the missing-file tool can re-link them.
- **Lyric timing and display.** Each song keeps its own offset (`-500`, `-100`, `+100`,
  `+500` ms and reset, limited to ±60 s); positive values delay the lyrics. Clicking a
  lyric line seeks to its adjusted time. The now-playing sheet follows playback and keeps
  the active line in the middle; the active line fills with accent colour according to
  the current line's elapsed time. Settings has lyric font size (10–24 px) and opacity
  (30–100%) sliders with a live preview.
- **Manual update check.** **Settings → About → Check for updates** shows the current version and the
  GitHub Releases URL. **Check for updates** queries the latest public release; when a newer
  tag exists, the Windows portable zip is downloaded automatically to the first writable
  updates folder (`Downloads/Lilt Updates`, the app data folder, or `%TEMP%/Lilt Updates`).
  The dialog shows the path and can open the folder. No library data is sent, and the
  running executable is never replaced.
- **Windows desktop integration.** A self-drawn tray icon with left-click restore and a
  right-click menu (Show Lilt, Play/Pause, Previous, Next, Desktop lyrics, Lock/Unlock
  desktop lyrics, Mini player, Quit Lilt). Closing hides to the tray by default;
  minimizing does too when enabled. Playback, track changes, sleep timers, fades and
  state saves keep advancing while hidden.
- **Desktop lyrics.** A borderless, always-on-top overlay in the style of KuGou's desktop
  lyrics: the current line is left aligned at the top, the next line is right aligned at
  the bottom, and both use the same per-song offset and opacity settings as the now-playing
  panel. The active line fills from left to right as it is sung: the already-played part uses
  the played colour and the remaining part uses the unplayed colour. Both colours can be
  changed in **Settings → Desktop → Desktop integration** and previewed live; the next line uses the
  unplayed colour at lower opacity. Lines never wrap or ellipsize; the font shrinks to fit
  so the full text is visible even in a narrow window. Text is drawn with a dark outline.
  When unlocked the overlay is a
  semi-transparent rounded dark card with a thin accent frame and a large floating toolbar
  (44 px targets, 38 px in narrow windows)
  (favourite, previous, play/pause, next, open player, lock and close); the whole lyric area
  can be dragged and double-click opens Now Playing. Locking removes the card and toolbar,
  makes the window fully transparent and click-through, and leaves only the outlined lyrics;
  an **Unlock** pill appears above them only while the pointer is over the lyrics. Click it,
  use the tray menu or use Settings to unlock. Settings has A−/A+ buttons beside the desktop
  lyric size slider, and Now Playing
  has a `词` quick button that only shows or hides the overlay. Unlocked, resize the window
  or scroll over it to zoom the lyrics proportionally: the size slider is the baseline at
  the 900×190 design size, and the lyric lines, toolbar buttons and icons scale together
  from the window height while long lines still shrink to fit. There is no fixed minimum
  or maximum window size. The visible card edge has a native resize band (8 points at the
  900×190 baseline, scaled with the card), so the standard horizontal, vertical and
  diagonal cursors appear on hover. The default size is 900×190. `Ctrl+Alt+L` toggles the
  window.
- **Mini player.** A compact always-on-top window with cover art, title/artist/album,
  previous/play/next, the single playback-mode button, a favourite heart, elapsed time and
  a seek bar. Its transport and seek actions go through the same playback engine and stay
  in sync with the main window. The companion windows only repaint when something actually
  changed — 60 fps while a track is playing, 4 fps when paused — instead of being woken on
  every frame of the main window, so having the mini player open no longer slows the full
  player down. The header can be dragged; the expand button returns to the full player.
- **Windows SMTC.** The system media flyout gets the current title, artist, album, play
  state, position/duration, shuffle and repeat mode. Its play, pause, previous and next
  buttons drive the same playback state as the main window and the tray.
- Global hotkeys work while another app is focused: `Ctrl+Alt+Space` (play/pause),
  left/right (previous/next), up/down (volume ±5%) and `L` (desktop lyrics). Tray,
  close-to-tray, global hotkeys, desktop lyrics, lock, lyric size and the mini player are
  all in **Settings → Desktop → Desktop integration**.
- 10-band equalizer at the target's exact frequencies and Q, 22 target presets, three
  preamp modes, bass boost, virtualizer, 0–200 balance, headroom suggestion and five
  stored device profiles; changes apply to the live audio source and persist after
  restart.
- Light, warm-dark (default), black, day/night (06:00–17:59) and follow-system themes,
  five accent colours, English/Chinese UI, generated cover artwork, accessibility-sized
  controls and responsive layouts.
- A **Sound output** picker with a test tone at the top of Settings, so a Windows default
  pointed at an HDMI screen can be changed without editing files.
- A separate, installable **Android APK** in `android/` built with Kotlin, Compose,
  Media3 and Room; see `android/README.md`. Android has the same local backup/restore
  route, with its own platform-specific JSON envelope and Room transaction.

## Keyboard

| Key | Action |
|---|---|
| Space | Play / pause |
| Ctrl+Right | Next |
| Ctrl+Left | Previous |
| Ctrl+F | Focus search |
| Escape | Close the top panel / clear search |

Global hotkeys (registered system-wide while Lilt runs, and also effective when the main
window is hidden in the tray):

| Key | Action |
|---|---|
| Ctrl+Alt+Space | Play / pause |
| Ctrl+Alt+Right | Next |
| Ctrl+Alt+Left | Previous |
| Ctrl+Alt+Up / Down | Volume ±5% |
| Ctrl+Alt+L | Desktop lyrics |

## Platform note

The requested target is an Android app. This folder holds the desktop program; the
Android APK is a separate Kotlin/Compose project in `android/` (see `android/README.md`).
Because the desktop program is a native Rust window, it cannot be "packaged" into an
APK by changing a file extension; the Android path is a real second build with the
requested Media3 foreground service, Room library and Compose screens.

Online lyrics are optional and off-switchable in Settings. The desktop build sends only
title, artist, album and duration to NetEase, QQ Music or LRCLIB. It contains no
advertising, analytics or crash-reporting SDK. Audio files, paths and listening history
are never uploaded. The Android manifest and permissions are documented separately in
`android/README.md`.
The tray icon, global hotkeys, companion windows and SMTC use `tray-icon`,
`global-hotkey`, egui viewports and the Windows `windows` crate. The SMTC integration is
built for Windows; the rest of the desktop program still builds on other platforms.
