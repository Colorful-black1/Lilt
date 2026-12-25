# Lilt for Android

This is the installable Android version of Lilt, rebuilt from the requested feature
set: a local-first music player with the same core route as the reference app
(scan → folder → play → queue → notification), plus optional online lyrics. It uses its own
name, icon, colours and copy.

## Theme packs

Settings -> General -> Appearance offers six skins: **Lilt Classic**, **Teyvat**
(parchment), **New Eridu** (black/yellow hazard), **Neon** (glass), **Soft**
(paper/sage) and **My Wallpaper**. The first five carry their own fixed palettes;
Classic keeps the existing light/dark/black selector and accent colours.

**My Wallpaper** copies a gallery image into `filesDir/themes/`, samples a dominant
accent from a 56 x 56 bitmap and paints the image behind a dark glass shell. Picking the
pack without an image opens the picker straight away, and the shell paints its dark base
even with no image set. `Clear` removes the image and returns the app to Lilt Classic.
Theme tokens are documented in `docs/ui-themes/` (relative to the repository root).

An offline HTML comparison prototype of the current Android/PC UI and the proposed R1 redesign can be
opened directly in a desktop browser at `prototypes/ui-lab/index.html` (repository-root relative path; no
server or network needed).

The **提瓦特** (Teyvat) and **新艾利都** (New Eridu) packs are independent visual
interpretations inspired by HoYoverse's *Genshin Impact* and *Zenless Zone
Zero*. They contain no original game assets; all related names and trademarks
belong to HoYoverse. See `NOTICE.md` at the repository root.

## Build

Requirements: JDK 17 or newer and an Android SDK with platform 35. The wrapper downloads
Gradle 8.13 and the dependencies on the first run.

```
cd app/android
./gradlew assembleDebug
```

On Windows:

```
.\gradlew.bat assembleDebug
```

The installable debug APK is written to:

```
app/android/app/build/outputs/apk/debug/app-debug.apk
```

For a profileable, R8-minified build (recommended for real performance checks,
Macrobenchmark and Baseline Profile generation):

```
.\gradlew.bat assembleRelease          # signed with the development key for sideloading
.\gradlew.bat :benchmark:assembleBenchmark
.\gradlew.bat :benchmark:connectedBenchmarkAndroidTest   # requires a connected device
```

The app ships `src/main/baseline-prof.txt` with `androidx.profileinstaller`.
The `:benchmark` module contains cold/warm startup and frame-timing scenarios
(`StartupTimingMetric`, `FrameTimingMetric`) targeting the `benchmark` build
type so measurements run with release-like ART/JIT behaviour.

Install it on a connected phone or emulator:

```
adb install -r app/android/app/build/outputs/apk/debug/app-debug.apk
```

The debug APK is signed with the committed development key
(`app/android/keystore/lilt-debug.keystore`), so later sideload builds can be installed over
the current one without uninstalling Lilt. For a store build, create your own signing key and
configure `signingConfigs` in `app/build.gradle.kts`.

## Put it on a phone

1. Copy `app/Lilt-0.3.0-debug.apk` to the phone by USB or a local file transfer.
2. Tap the file in the phone's file manager. If Android asks, allow that file manager to
   install unknown apps.
3. Open Lilt and allow audio access. The first scan starts automatically in the background;
   the refresh button in Settings scans again with visible progress.
4. For the notification controls on Android 13+, allow notifications when asked.
5. Optional: open **Settings → System & integration (系统与集成) → Floating lyrics (悬浮歌词)** and turn on
   **在其他应用上层显示**. If Android opens the display-over-other-apps screen, allow Lilt
   there; this is needed for the floating lyric overlay and for the lock-screen player to
   appear automatically. The now-playing page's bottom **词** action (or **工具** sheet switch)
   toggles floating lyrics, and **锁定位置与控件** can be undone in Settings.
6. The media notification also has a **heart** (favourite) and **词** (floating lyrics)
   action. **Settings → 系统与集成 → 锁屏与通知** has the lock-screen player switch and a
   **预览锁屏界面** row that opens `LockScreenActivity` with `EXTRA_PREVIEW`.

This debug APK is for testing and sideloading, not for a store listing. A store build
needs a release signing key and an `.aab` produced with `bundleRelease`.

## What is implemented

- Kotlin + Jetpack Compose, one activity and Compose Navigation.
- MediaStore scan for mp3, flac, ogg, opus, wav, m4a, aac and m4b, persisted in Room.
  Startup, resume and MediaStore `ContentObserver` refreshes run silently in the background;
  stale rows are removed and new songs appear without reopening the app. Manual rescans in
  Settings still show progress, and scan errors remain visible.
- **Filename tag fallback.** When MediaStore reports a blank title/artist or the
  `<unknown>` placeholder, a filename such as `周杰伦 - 晴天`, `Aimer-After Rain`,
  `01. Artist - Title` or `(02) Artist-Title` is split into artist and title for display.
  `7 Rings` and `1984` stay titles; real tags and single-song tag overrides always win.
- Folder-first browsing with breadcrumbs, recursive play/shuffle and folder counts.
- Include-only and exclude folder rules that rebuild the visible library immediately.
- **R1 Soundfield information architecture (native default).** The native app now ships
  the R1 interface directly: a persistent **4-tab bottom bar** (`首页 / 曲库 / 搜索 / 队列`,
  62 dp height, 48×28 dp active icon pill) with a **floating 22 dp rounded mini player**
  above it on main tab pages. There is **no legacy QueueButton strip**. Home is a local
  dashboard (`Lilt 声场` title + settings gear, today/week/library stat hero, **8-grid**
  shortcuts `我喜欢 / 歌单 / 文件夹 / 最近添加 / 排行榜 / 历史 / 书签 / 均衡器`, play-all/shuffle,
  horizontal recent shelf, your-queues card, top-played and a Quark online-vs-offline card).
  **曲库** is one hub with 10 scrollable capsules in order `歌曲 / 专辑 / 艺术家 / 我喜欢` (first
  four visible) + `歌单 / 文件夹 / 最近添加 / 排行榜 / 历史 / 书签`. Song rows show duration (≥400 dp)
  + **heart** + **More (`⋮`)** with no always-on quick-enqueue icon; **swiping a row left**
  reveals a `下一首 / 入队` drawer (−52 dp settle threshold, −160 dp open, mutually exclusive
  with multi-select/reorder). **队列** opens the queues hub with two segments `当前队列 (N)` /
  `命名队列 (N/20)`. Album, artist, playlist and queue details share a dark cover-derived
  gradient **Hero** (`R1DetailHeroHeader`, ≥5:1 contrast against `#F8F3EE` text). Album and artist detail
  pages support play all, shuffle, queue and playlist actions. Favourite hearts appear
  in the library, folder, playlist, search and now-playing screens; a liked song shows a
  filled **red** heart (the one colour that leaves the accent palette, so the state reads
  the same way as the emoji under any theme and accent). An empty Favorites page
  offers a **Browse songs** button that jumps straight to Library → Songs instead of
  dead-ending.
- **Listening time.** The playback service records the time actually played into a
  local daily table, so today, this-week (Monday start) and all-time totals survive
  pauses, track changes and restarts. The home card switches between auto, minutes
  and hours; the choice is stored with the other settings and included in backups.
- **List tools** on the song views and folder pages: title, artist, album, duration, date
  added, play count, last played, track number and file name sorting with an
  ascending/descending toggle that survives restarts. Chinese titles, artists, albums and
  folders use pinyin collation, and the A–Z strip uses the pinyin initial (each letter is a
  22 × 18 dp target with a press scale, so the narrow rail can be used with a thumb). Multi-select
  supports batch favourite, queue and playlist actions; the batch heart reflects the real
  selection state (outline until every selected song is liked, then filled red) and the tap
  toggles in the direction the icon shows, so on the Favorites page it removes the selection
  from favourites instead of re-adding it, and rows that leave the list drop out of the
  selection count. Per-playlist multi-select removal remains in the playlist app bar.
- **Floating list controls.** Every song list shows a bottom-right pair only while you
  scroll: **Back to top** above **Locate current song**. They appear when the list moves,
  fade out about five seconds after it settles, and come back on the next scroll. Back to
  top only appears once the list is scrolled down, and locate only when a playing song is
  in the list, so neither offers a tap that would do nothing. On lists that show the A–Z
  rail the pair shifts left so it never covers the letter targets.
- **Playlist building and undo.** Playlist detail has an **Add songs** action in the app bar
  and in the empty state. It opens a searchable, multi-select sheet that lists only tracks
  the playlist does not contain yet, and reports the added count in a snackbar. Removing a
  batch from a playlist shows `Removed n songs` with **Undo**, which hands the original
  indexes to a single Room transaction so the exact previous order comes back.
- **Live queue & queues hub.** The queues hub (`队列` bottom tab) shows `当前队列 (N)` (live
  player queue rows with tap-to-play, remove, save-current prompt and `QueueSheet` sheet
  editor) and `命名队列 (M/20)` (saved queues with play, resume info, rename, M3U import/export,
  delete confirmation). Because native saves a snapshot of the current live queue via
  `vm.saveCurrentQueue(name)`, the button label is honestly **存为命名队列 / 保存当前队列** (no
  fake empty-queue creation). The player bottom **队列** key also opens the `QueueSheet`.
- **Bottom chrome by route (`R1Shell.kt` `R1AppShell`).** Main 4 tabs (`home`, `library`,
  `library/{tab}`, `search`, `queues`) show floating mini player + 4-tab bar. Detail routes
  (`playlist/{id}`, `album/...`, `artist/...`, `queue/{id}`) and `quark-finder` show **only**
  the floating mini player above system nav-bar inset. `player`, `lyrics-view/{id}`,
  `lyrics/{id}` (editor), `settings`, `about`, `equalizer` and maintenance pages hide both.
  Tapping a song in a list still plays in place; the full player opens from the mini player.
- **Mini player controls and swipe.** The floating mini player's right controls are
  **`[playback mode] [38 dp accent circle play/pause] [heart]`** (no QueueButton strip). Swipe
  left on the strip for the next track and right for the previous track; the
  cover/title/artist strip follows the finger and reveals the track that the current playback
  order (including shuffle) will actually play, with its direction label while dragging.
  Releasing past the distance threshold or flicking completes the slide, otherwise the strip
  springs back. The progress bar and the three
  controls stay fixed, both track changes are also exposed as custom accessibility actions,
  and tapping the bar still opens the full player.
- **Search** is grouped into songs, albums, artists, folders and playlists, highlights the
  matching text, and keeps the last 12 queries for one-tap reuse. Opening Search focuses the
  field and raises the keyboard once; a restored query is left alone so the keyboard is not
  forced open again. The globe button in the Search bar opens **Online songs**
  (`quark-finder`), an optional Quark share-link finder backed by an in-app
  WebView on gequbao. The WebView is only created while this page is open; if
  Cloudflare shows a verification page it expands automatically for the user to
  pass and collapses once connected, and otherwise stays transparent and hidden
  from accessibility (`NO_HIDE_DESCENDANTS` on a wrapper view). Submitted searches
  call `/api/pre-s` inside the page session (10-minute in-memory cache); tapping
  a song opens `/music/{business_key}` once and reads `window.appData` (never the
  play/download APIs or any audio stream — `.mp3`/`.flac`/`.m4a` requests are
  intercepted with an empty response). Decoding `mp3_extra_urls` `share_link`
  Base64 locally yields `https://pan.quark.cn/s/...` links with **Copy link** /
  **Open** (and **Copy code** when a `pwd` is present), plus a **Song page**
  shortcut for the external browser. A paste box at the bottom decodes `/dp/...`
  or direct `pan.quark.cn/s/...` links offline. It never downloads audio, needs
  no storage permissions and touches neither Room nor the library scanner.
- **R1 settings (7 categories, single page).** Settings has a top rounded search bar and one
  horizontally scrollable row of 7 capsules (`外观 / 播放与音频 / 曲库与扫描 / 歌词 / 系统与集成 /
  数据与备份 / 关于`), with the active category's groups in full-width cards below. Typing
  searches across all 7 categories and renders matching items **directly operable** (chips
  unselected while searching, `key(id)` preserving row state, `BasicTextField` outside the
  filtered list so IME caret is never rebuilt). Floating lyrics and lock screen live in
  `系统与集成` (notification permission reads real `areNotificationsEnabled()` and opens
  system notification settings). **About** is inline in `about` (version `0.3.0 · Lilt 声场`,
  manual update check/install and the 3 network-boundary privacy notes; `AboutScreen`
  wrapper is kept for the `about` route). Theme mode includes `day_night` and `eq_layout`
  (`"faders"` default / `"sliders"`) is a new optional preference key; all pre-existing
  SharedPreferences keys are unchanged.
- **Lyrics** are stored per song in Room, support LRC timestamps with the current line
  highlighted in the player, plain text, and import from a local `.lrc`/`.txt` document.
  The app does not write `.lrc` files into the music folders.
- **R1 now-playing page & lyrics viewer.** Player top bar has collapse chevron, centered
  `正在播放` + `本地 · FORMAT` and a right **`⋮` right-anchored `R1DropdownMenu`** keeping all
  14 overflow items (right edge at screen width −12 dp, 4 dp below trigger, flips/clamps
  within screen). Below the cover (adaptive size formula, upper `verticalScroll` column)
  is left title/artist + right bookmark button (heart lives in transport, not title row)
  and real format + `本地` quality tags (never fabricating kHz/kbps when `SongEntity` lacks
  them). Under tags is the **centered 3-line sandwich lyric preview** (`prev / cur / next`,
  fixed 20/28/20 dp cell heights, `\u00A0` placeholder on out-of-range lines so height
  never jumps, no left accent bar, `cur` 20 sp bold accent): **the whole block, including
  whitespace, taps into `lyrics-view`**. Pinned bottom holds spectrum (when enabled), seek
  bar, non-default badges (speed/A-B/stop-after/sleep/EQ only when active),
  **`CenteredTransport` (`leading` = mode button with short label, `trailing` = heart,
  equal-weight side slots keeping play circle dead-center)** and bottom 5 actions
  **`工具 / 歌词 / 队列 / 添加到 / 词`**. **`工具`** is a real `ModalBottomSheet`
  (`ui/ToolsSheet.kt`) aggregating EQ, speed, sleep, A-B set/move/clear, stop-after,
  lyrics view/edit/search, bookmark, floating lyrics (real overlay permission check),
  save named queue, add to playlist, tag edit, Quark finder link and delete.
  The **`lyrics-view` viewer** keeps centered auto-scrolling lines with edge fade and tap-to-seek,
  with bottom-left **`偏移` pill** opening an above-anchor `Popup` (outside-tap & Back dismiss)
  beside search/edit icons, `SeekBar` and `CenteredTransport` (mode left, heart right).
  All selection/picker surfaces use true `ModalBottomSheet` (`AddToPlaylistSheet`,
  `AddSongsToPlaylistSheet`, `LyricsSearchDialog` — narrow `候选 / 预览` segmented tabs,
  ≥600 dp dual columns, provider failure text); simple confirmations stay `AlertDialog`,
  and **删除歌曲** uses **two mutually exclusive cards** (`保留本地文件` default →
  `onConfirmRemove`, `永久删除文件` red warning → `onConfirmLocal`). EQ has `R1EqCurve`
  response curve + `推子 / 滑条` layout switch persisted in `eq_layout`. All `R1DropdownMenu`
  instances are right-anchored at screen-right −12 dp. **Play next** from any song menu queues a song
  right behind the current one and works in shuffle too.
- **Immersive player motion and real spectrum.** The player and full-screen lyrics keep
  the current cover's colours for Classic, while the named theme packs supply their own
  light parchment / white paper / hazard / neon backdrop so the player reads as part of
  the selected theme. The palette fades across song changes and drifts slowly. The cover
  breathes by 1.8 % only while playing, title/artist changes slide and fade, lyric lines
  ease between emphasis sizes, and play/pause uses a short icon morph plus a 90 ms press
  scale — there is no expanding ring on every state change. The album page has
  a grid/list toggle with a 30 ms stagger for the first cards. When
  **Settings → Playback → Audio visualizer** is on, a 64-band spectrum comes from a
  pass-through Media3 audio processor running a Hann-windowed FFT on the decoded left
  channel and renders 32–80 centre-mirrored hairline filaments above the seek bar with
  the pack's three-colour palette, soft glow and small peak sparks (New Eridu uses square
  tips). It uses no microphone permission, holds the last snapshot when paused and stops
  analysing when the switch is off. The low-bass bands also drive a cover halo and
  background pulse. The cover yields space on shorter screens and the lyric and title
  blocks reserve their normal height, so the spectrum stays visible directly above the
  seek bar without pushing the transport off screen. System animator scale 0 disables the continuous motion.
- **One press vocabulary.** Every custom tap surface goes through `Modifier.liltClickable`:
  the Material ripple plus a short press scale, and a light haptic tick on controls that
  flip a state (favourite, playback mode, the floating-lyrics 词 toggle). The player quick
  actions show their on state as a filled pill plus an animated tint instead of a hue swap
  on a 21 dp glyph, controls that cannot act are dimmed to 38 % (the transport with no
  track, "Add to" without a current song, the queue button on an empty queue, playlist
  action pills), song rows and the mini player answer a press with a scale, and the row
  tint is drawn under the ripple so a re-tap is still visible. Haptics follow the system
  touch-feedback setting; the emulator has no motor, so this is device-verified only.
- **Add to playlist.** The player overflow, song menus, search results and batch
  selection open one KuGou-style “Add to” sheet. It lists favourites, a new-playlist
  action and every existing playlist with cover and count; several playlists can be
  selected at once. Creating a playlist from the sheet adds the current song(s)
  immediately, and duplicate songs are ignored. Shuffle now loops the shuffled queue, so
  playback does not stop at the end and the next control always has an effect.
- **System-bar aware layout.** The home mini player and the player transport apply the
  platform `navigationBars` inset, so their buttons sit above both gesture navigation and
  the taller 3-button navigation bar. No fixed bar height is assumed. The mini player now
  carries the same single playback-mode button as the full player (in-order, list loop,
  single loop, shuffle) plus a working favourite heart beside play/next, so the mode and
  the favourite state can be changed without opening the full player. Album-art colour
  sampling runs on `Dispatchers.Default`, and the cover halo is a radial gradient instead
  of a 42 dp `RenderEffect` blur, which removed the multi-frame hitch when the full player
  opened from the mini player.
- **Notification media actions.** The media card has favourite and floating-lyrics buttons
  alongside the transport. The transport is kept in the system's central play slot; on
  Android 12 and older the custom notification provider places the five actions in the
  order favourite, previous, play/pause, next, lyrics. The favourite shares the same Room
  state as the library and the in-app player; the lyrics button toggles the floating lyric
  overlay, explains the overlay permission when it is missing, and carries its own on/off
  icon (the 词 glyph inside a ring while the overlay is showing) that is refreshed through
  the media button preferences whenever that state changes.
- **Lock-screen player.** With a track loaded, locking the phone shows a full-screen Lilt
  player with the clock, album art, title, seek bar, the favourite heart on the left, one
  playback-mode button on the right, and a centred previous/play/next row. The title is
  centred without a top-right heart. The mode button cycles in-order, list loop, single
  loop and shuffle; its icon and label show the current state, and the choice is shared
  with the app and saved in settings.
  Saved LRC lyrics appear below the title in a five-line
  window that highlights the current line and fills it with the accent colour from left to
  right as it is sung, then slides as playback advances; the line wraps
  to two lines when needed; a three-line window is used when the lyric area is short. **R1 bidirectional unlock**:
  **swiping left OR right** past **104 dp** (`|dx| >= 104.dp`, horizontal intent `|dx|>8 dp` and
  `|dx|>|dy|`) — **or tapping the bottom `‹‹ 滑动解锁 ››` outward-arrows hint**, or pressing hardware Back —
  calls `onUnlock = { finish() }` and reveals the system PIN/pattern screen; it **never calls
  `requestDismissKeyguard` and never bypasses the secure keyguard**. The foreground block follows
  the finger via `translationX` (clamped to ±1.6×threshold) and springs back on short drags or
  cancel; pure vertical swipes abort without unlocking, and touches starting inside the
  **SeekBar, transport row or unlock hint** (measured window bounds + 4 dp pad) are excluded from
  the drag recognizer so seek-bar drags and button taps work untouched.
  The setting defaults on and can be turned off or previewed in **Settings → 系统与集成 → 锁屏与通知**.
  Automatic display uses the same display-over-other-apps permission as floating lyrics.
  With the system animator scale at 0 the unlock hint stops pulsing and lyric changes become
  static fades.
- **Session restore and playback-mode memory.** The single playback-mode control writes
  shuffle/repeat to settings and survives a restart. The playback service writes the last
  queue, song, index and
  position to a local session file every five seconds and on pause, seek, task removal and
  destroy. A cold start loads it paused, shows the saved song in the mini player, and Play
  continues from the same position; it never autoplays. Missing files are skipped and tag
  overrides are applied. Page/search state and the transient session are not restored
  from the backup.
- **Manual update check.** About shows the current version and the GitHub Releases URL.
  Checking downloads a newer APK automatically; **Install update** hands it to the system
  package installer, which may ask for permission to install unknown apps. The APK is
  signed with the committed development key so later sideload builds can be installed over
  earlier ones.
- **Online lyrics (optional).** When a track starts without lyrics, the playback service
  queries NetEase Cloud Music, then QQ Music and finally LRCLIB, and writes the match into
  Room. The best-ranked recording is applied automatically; when several distinct
  recordings exist, the best match is still written immediately so the player, lock
  screen and floating lyrics show it without a manual choice, the source chip shows
  `N versions`, and the full-lyrics search opens a provider-wide keyword dialog.
  The search skips results without lyrics and previews the first playable one; choosing
  a version updates every surface and keeps the per-song offset. Fetched text is
  converted from Traditional to Simplified Chinese by default (the shared
  `assets/zh_t2s.tsv` table), and NetEase/QQ translations are stored as `//` lines and
  shown smaller under each line in the full-lyrics screen. Settings has a master switch,
  a preferred-source selector, simplified/translation switches and a cache clear button.
  Room v10 adds `lyrics.provider`; the migration clears the old lookup state so cached
  misses do not block the new providers. Only title, artist, album and duration are sent;
  audio files and paths never leave the device.
- **Lyric timing and display** are adjustable. Each song keeps its own offset (`-500`,
  `-100`, `+100`, `+500` ms and reset, limited to ±60 s); positive values delay the lyrics.
  The player, full-screen lyrics and lock screen all fill the active line by its elapsed
  time. The editor shows the adjusted timestamps and saves the offset with the text. Settings has
  lyric font size (12–24 sp) and opacity (35–100%) sliders with a live preview.
- **Frame-accurate lyric wipe.** The media controller only publishes the position twice a
  second, which used to make the karaoke fill and the seek thumb jump in half-second bursts.
  `Playhead` keeps the last sample and projects it with the frame clock, snapping on every
  new sample, and every surface reads it in a draw scope instead of composition. The wipe
  itself is painted rather than re-laid out: the line is measured once, painted in the muted
  colour, then painted again in the accent colour clipped at a fractional pixel of the filled
  part. Wrapped lines share the visible characters in reading order (`lyricLineFill`), so the
  first line finishes before the second starts. Nothing recomposes or re-measures as the fill
  advances, so it glides at display rate on the player strip, the full-screen page and the
  lock screen instead of stepping from one character to the next. The seek rail and
  mini-player bar draw straight from the playhead, the lock-screen slider samples it in
  100 ms steps, and a released seek is held until the controller confirms it. The full-screen
  lyrics page no longer restarts its composition on each sample or on the 20 Hz visualiser
  pulse — the backdrop, cover halo and analyser energy are read in the draw phase.
- **An idle page is really idle.** The full-screen backdrop used to drift from an infinite
  transition, so the player and lyrics pages repainted four full-screen gradients on every
  display frame, even while paused, leaving no headroom for the lyric wipe on phones. The
  drift is now sampled ten times a second while playing and stops completely when paused:
  both pages render zero frames while paused (checked with `dumpsys gfxinfo`) and hold 60 fps
  with no missed vsync at 1080×2400 while playing.
- **Floating lyrics.** A compact always-on-top lyric outside the app. It shows only the
  current LRC line with the same per-song offset and opacity, plus a separate 18–44 sp
  maximum size; the line auto-shrinks so it fits on one row. The line is filled from left
  to right as it is sung; the played and unplayed colours can be customised in
  **Settings → Lyrics → Floating lyrics** and previewed there. It needs the optional
  **display over other apps** permission; Settings opens the system screen when it is
  missing, and the now-playing **词** button answers a missing permission in place — the
  page grows a one-line "allow display over other apps" row with a **去开启** button instead
  of throwing the user into system settings, and the overlay switches itself on when the
  activity resumes with the permission granted. Unlocked mode is a small semi-transparent
  card with a drag grip, lock and close buttons (borderless ripple plus a short press scale;
  tapping the lyric itself opens the app, dragging still moves the window). Locked mode
  removes the card and buttons completely, leaves only the outlined lyric and makes the
  window click-through (`FLAG_NOT_TOUCHABLE`); unlock it in Settings.
  The now-playing page has a **词** quick button that only shows or hides the overlay, while
  size, lock state and lyric colours stay in Settings, where the floating size slider also has
  explicit **缩小 / 放大** buttons. While the in-app full-screen lyrics page or editor is in
  the foreground the overlay hides itself so it never covers the song title or duplicates the
  lyric page; leaving that page, or pressing Home so another app is in front, restores it
  without changing the floating-lyrics switch, permission or saved position. The overlay runs inside the existing playback service,
  not a second foreground service, so it always uses the same MediaSession as the
  notification.
- **Home-screen widget.** A resizable RemoteViews card with cover, title, artist,
  elapsed/total time, progress and previous/play-pause/next buttons; tapping the card opens
  Lilt. The playback service pushes state to it on changes and once a second while playing,
  and the transport buttons use a short-lived MediaController, so widget, app and
  notification stay in step; after a button press the receiver redraws the widget from the
  cached snapshot immediately, so the play/pause glyph does not wait for the next service
  push. Add it from **Settings → Lyrics → Floating lyrics → Add home screen
  widget**. The launcher's pin support varies; a fallback instruction is shown when pinning
  is unavailable.
- **A-B loop.** The now-playing screen has A, B and Clear controls. A marker uses the
  current position, B must be later than A, and the playback service checks the position
  every 100 ms so the loop also works with the screen off or the app in the background.
  Changing tracks clears the markers. The loop state travels over MediaSession custom
  commands; no second player is created.
- **Stop after this song.** The player has a one-shot toggle. The playback service checks
  the position every 100 ms and pauses in the last 180 ms of the track, then seeks to 0:00
  so the same song remains loaded. Changing tracks clears the toggle. Because the check
  runs in the existing service, it also works with the screen off or the app backgrounded.
- **Deleting songs.** Every song menu and the now-playing menu have **Delete**. The
  confirmation dialog offers **Also delete local file**, off by default. Unchecked, the
  button reads **Remove**: the song is removed from Room and from all playlist and queue
  references, the file stays on disk, and its folder + file name are stored in the
  `removed_songs` table so MediaStore rescans skip it. Checked, the button reads **Delete**
  and the app uses the permanent MediaStore delete flow: Android 11+ opens the system
  delete confirmation after the in-app dialog, Android 10 handles
  `RecoverableSecurityException`, and Android 8–9 requests `WRITE_EXTERNAL_STORAGE`
  (capped at API 28). Deleting the current track advances to the next live queue item;
  cancelling or denying the system prompt changes nothing. **Settings → Data → Removed
  songs** shows the count with **Restore**, which clears the table and silently rescans.
- **Duplicate songs.** **Settings → Library → Duplicate songs** groups tracks with the same
  normalised title and artist and a length within two seconds. Each group marks the
  highest-bitrate, then largest copy **KEEP** and lists format, estimated bitrate, size,
  duration and folder path for every copy; tap a row to play that copy. The screen only
  reports — audio files are never deleted or renamed.
- **Missing-file re-linking.** A MediaStore rescan deletes rows for files that moved, but
  playlists, queues, favourites, lyrics, bookmarks and history keep their old ids. Room v8
  stores the last-known title, artist, album, folder and file name in `missing_songs`
  before the stale overview row is removed. **Settings → Library → Missing files** lists each orphan
  with the playlists/queues and saved data that point at it. Pick a replacement from the
  current library and one Room transaction rewrites every reference and removes the old
  missing row; conflicts keep the existing row for the new id.
- **Local backup and restore.** **Settings → Data → Backup & restore** writes one versioned JSON
  file through the system file picker. It contains playlists, queues, favourites, play
  counts, listening time, history, bookmarks, lyrics and offsets, tag overrides, folder
  rules, recent searches, EQ settings (including shuffle/repeat) and app settings; audio files and the
  transient playback session are never included. Restore asks for
  confirmation, resolves backup song ids against the current library (by id, then folder +
  file name, then title/artist/duration), replaces the user tables in one Room transaction
  and applies the settings. References to files that are no longer present are skipped and
  reported, never invented. No storage permission is added because the system document
  picker owns access to the chosen file.
- **Single-song tag editing** for title, artist, album, year and track. Tags are a
  non-destructive Room overlay: the audio file is not rewritten, the values survive
  MediaStore rescans, and **Reset to scanned tags** removes the override. The edit entry
  is in every song menu and in the now-playing menu.
- **Sleep timer** runs in the playback service: custom hours/minutes, stop after a number
  of songs, “after this track”, fade-out, countdown and cancellation. It keeps running
  with the screen off.
- **Play/pause fades** are configurable from 0 to 4 seconds in 250 ms steps.
- **Queue position memory** stores the current index and position for named queues, both
  periodically and on pause, and resumes there when the queue is tapped again. It can be
  turned off in Settings.
- **History and bookmarks.** Playback history keeps the latest 200 starts and can be
  cleared. A bookmark stores a song position plus an optional note; bookmarks are listed
  in the library and as one-tap chips on the now-playing screen.
- **Room database v13** with separate `song_state` and `listen_daily` tables for
  favourites, play counts, last-played time and daily listening seconds, so a MediaStore
  rescan cannot wipe user data. It also stores bookmarks, search history, lyrics with a
  per-song offset, named queue positions, virtual tag overrides and `missing_songs`
  metadata for relocated files. Upgrades from v1…v10 keep the existing library,
  playlists, queues and user state.
- **Play counts** are recorded after 30% of a track has been heard; history is recorded at
  playback start.
- Playback through Media3 ExoPlayer inside a foreground `MediaSessionService`:
  notification controls, lock-screen controls, headset/Bluetooth media buttons, noisy
  headphone pause and audio focus.
- Gapless-ready contiguous queue, previous-restarts-after-10-seconds, shuffle and the
  three repeat modes. Previous/next are explicit play actions: if the player is paused,
  the new track (or the restarted current track) starts playing immediately.
- Up to 20 named queues, same-name Replace/Merge policy, M3U export and import with a
  tested round trip. Tapping a queue opens its song list; the play button still resumes the
  saved position.
- Playlists with create, rename, delete, add/remove songs and M3U export/import. Playlist
  and queue detail screens have a reorder mode with up/down controls that save immediately.
- Ten-band equalizer (31.5 Hz to 16 kHz, ±15 dB) with all 22 desktop presets, preamp
  Off/Headroom/Boost, a peak-based headroom suggestion, bass boost, virtual surround where
  supported, left/right balance and one saved profile per output device. On Android 9+
  this uses `DynamicsProcessing`; Android 8.0–8.1 falls back to the platform equalizer.
- Full sleep timer (custom time, song count, after this track, fade, countdown, cancel)
  that runs in the playback service, play/pause fades up to four seconds, queue position
  memory, playback speed 0.50–3.00× with a one-tap reset to 1.00×, search, warm light/dark/black/system themes, five accents,
  and a switchable English/Chinese interface.

## Deliberately not in this build

Batch tag editing, cover replacement, embedded ReplayGain writing, drag-to-reorder (the
playlist and queue up/down controls are available), pinyin letter buckets, a lyric-only
home-screen widget, quick-settings tile, Android Auto, Chromecast and audio trimming are
later rounds. They are not simulated with fake data. Backups are
platform-specific today; importing a desktop backup on Android (or the reverse) is not
implemented.

## Privacy and permissions

The manifest requests media reading, notifications, the media-playback foreground service,
wake lock, `SYSTEM_ALERT_WINDOW` for floating lyrics and the automatic lock-screen player,
and `INTERNET` plus `ACCESS_NETWORK_STATE` for the optional online lyrics feature. The
overlay permission is optional, is only requested when the user turns the feature on, and
is never needed for playback. Online lyrics are optional and can be turned off in Settings;
the app sends only the track title, artist, album and duration to NetEase, QQ Music or
LRCLIB. It contains no advertising, analytics or crash-reporting SDK. Media3 also
declares `ACCESS_NETWORK_STATE`; Lilt keeps it for the online lyrics feature.

## Verification in this workspace

- `./gradlew assembleDebug` passes and produces the APK above.
- `./gradlew testDebugUnitTest` passes unit tests for M3U round trips, path imports,
  include/exclude filtering, album/artist grouping, sorting, search grouping, the letter
  index, filename tag fallback and track-prefix handling, LRC parsing, lyric offsets,
  wrapped-line karaoke fill fractions, floating lyric line windows and font clamping, widget
  progress/time formatting, backup JSON round trips, platform/format rejection, song
  reference resolution, A-B loop bounds, stop-after bounds, playhead projection between
  controller samples, duplicate grouping, missing-reference grouping, EQ curves/profiles,
  queue resume positions, list reordering, virtual tag merging, online lyric
  matching/cleanup and playback-session JSON round trips.
- `./gradlew connectedDebugAndroidTest` passes the Room 1→2, 2→3, 3→4, 4→5, 5→6, 6→7,
  7→8 and 8→9 migration tests on an Android 15 emulator.
- The APK was installed on an Android 15 emulator and the main flows (filename-derived
  artist/title, online lyric lookup and candidate selection, stop-after, duplicate grouping,
  missing-file re-link, backup export/restore, floating lyrics, home-screen widget, lyric offset,
  tag editing, locate-current, playlist/queue reorder, sleep/fade, equalizer and queue memory)
  were exercised. Early per-round screenshot folders have been cleaned up; current native
  reference captures from the UI Lab pass are stored locally (gitignored) in
  `base/app/checks/ui-html-lab/reference/android/`, and the matching live HTML Baseline scenes
  (every screen/dialog/state with source-code anchors) are catalogued in
  `prototypes/ui-lab/screen-matrix.md`.
- **R1 native verification (2026-12-26).** `./gradlew testDebugUnitTest` passes **177 tests
  across 23 suites (0 failures / 0 errors)**; `./gradlew assembleDebug` and `assembleRelease`
  (with R8 minification and `lintVitalRelease`) both pass offline with BOM `2025.04.01` unchanged.
  On a dedicated test AVD (`lilt_ui_ref`, never touching other emulators) with a 47-song fixture,
  **74/74 end-to-end UI checks pass** (bottom chrome routes, right-anchored menus, row swipe and
  real Room queue/playlist writes via SQLite checks, player/lyrics transport centering,
  whole-preview navigation, BottomSheets, two-card delete, EQ layout persistence and preset
  curve redraw/reset, 7 settings categories and cross-category search to system notification
  settings, all 10 lock-screen gesture cases and mini-player swipe/mode/heart). Reports and
  screenshots are kept locally (gitignored) in `base/app/checks/native-r1-verify/android/`.
- Still requiring physical-device verification: headset-unplug handling (protected system
  broadcast, cannot be injected reliably via adb) and real-phone audio routing.
