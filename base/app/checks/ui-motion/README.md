# UI motion, playlists and audio visualizer check

Branch: `feat/ui-motion-refresh`

Version: Android `0.2.2` / versionCode `4`; desktop `0.2.2` (unchanged)

The task brief in `docs/UI-美化.md` is written for a web player. The repository
is a native Rust/egui desktop app plus a native Jetpack Compose Android app, so
the same design rules were implemented with each platform's own motion and
audio APIs. No web framework or animation dependency was added.

## What was verified

- Android now-playing page:
  - cover-derived background, gradient wash and slow drifting light;
  - cover breathing while playing and settling when paused;
  - animated title/artist change and play/pause icon morph;
  - custom drag seek bar with enlarged thumb and live time label;
  - real 16-band spectrum measured from the decoded left channel;
  - the first three spectrum bands drive a cover halo and background pulse;
  - the lyric and title blocks reserve their tallest normal height, so a
    one-line or two-line lyric no longer moves the seek bar and transport;
  - quick actions stay above the gesture bar on a 1080 × 1920 phone.
- Android full-screen lyrics:
  - cover-tinted immersive background and small cover thumbnail;
  - centred auto-scrolling line, animated emphasis, tap-to-seek and offset
    controls;
  - designed empty/no-match state with retry, AI fallback and edit/import.
- Album library:
  - grid/list toggle, uniform square covers, current-album border, press
    feedback and a 30 ms stagger for the first cards.
- Settings:
  - **Playback → Audio visualizer** switch is present and persists;
  - it is included in the local backup settings.
- Desktop now-playing:
  - actual embedded-cover palette when art exists, generated fallback
    otherwise;
  - 900 ms palette cross-fade, drifting background, breathing cover;
  - low-band-driven cover halo and background pulse;
  - play/pause call-to-action morph, lyric emphasis and animated
    spectrum strip with a perceptual boost for quiet passages;
  - **Settings → General → Audio → Audio visualizer** switch.
- Desktop transitions:
  - 200 ms background fade-through when the page, detail page or folder
    changes;
  - 220 ms now-playing entrance with a 12 px rise and an opaque backdrop
    scrim;
  - 260 ms native mini-player → full-window geometry expansion on Windows;
  - reduced motion skips the page fade and the window tween.
- Add to playlist (Android and desktop):
  - one shared “Add to” surface with favourites, new playlist and every
    existing playlist;
  - multi-select: one batch can go to several playlists at once;
  - cover thumbnails and per-playlist song counts;
  - create-and-add from the same surface;
  - duplicates are ignored and rows that already contain the whole batch are
    shown as already included;
  - entry points: player overflow, every song menu, search, album/artist
    detail, playlist/queue detail and the batch selection toolbar.
- Android shuffle:
  - shuffle now loops the shuffled queue internally, so playback continues
    instead of stopping at the end;
  - the next control wraps at the end instead of doing nothing;
  - the mode button still reads “Shuffle”; the internal repeat-all flag is not
    exposed as a separate mode.

## Evidence

Android screenshots were captured from the debug APK on the Pixel API 35
emulator. The current player checks use `1080 × 1920` at density `420`; the
earlier lyric, library and settings captures use `1080 × 2400`. Desktop
screenshots use the native `--screenshot` path at `1180 × 780`.

| File | What it shows |
| --- | --- |
| `01-android-now-playing.png` | Playing state, cover breath, live bars and the new stable control column |
| `02-android-lyrics.png` | Immersive timed lyrics with current-line emphasis |
| `03-android-lyrics-empty.png` | No-match lyric state with retry, AI fallback and edit/import |
| `04-android-album-grid.png` | Two-column album grid, current-album border and play affordance |
| `05-android-settings-visualizer.png` | Audio visualizer switch and explanation |
| `06-pc-now-playing.png` | Desktop player with cover palette, motion controls and spectrum |
| `07-pc-page-fade.png` | Mid-fade page change; only the content area dims |
| `08-pc-player-enter.png` | Mid-entrance player; the page below no longer shows through |
| `09-android-lyrics-stable.png` | Two-line active lyric with the transport at the same height as the one-line case |
| `10-android-lyrics-one-line.png` | One-line active lyric; the seek bar and transport stay at the same height |
| `11-pc-add-to-playlist.png` | Desktop multi-select add-to-playlist dialog with favourites, create field and per-playlist counts |
| `12-android-add-to-playlist.png` | Android “Add to” sheet with favourites, new playlist and already-included playlists |
| `13-android-playlist-multi-select.png` | Two playlists checked for one batch |
| `14-android-playlists.png` | Rock and Test playlists after the multi-select add |

Desktop mini-player expansion measured with `GetWindowRect` while the expand
button was clicked (outer bounds in screen pixels, 96 DPI):

```text
mini player              2100,  72  420 × 176
~20 ms after click       1589, -67  828 × 627
~40 ms after click        380, 147 1144 × 792
~60 ms after click        187, 181 1195 × 818
final                     182, 182 1196 × 819
```

The final `1196 × 819` outer rect is the saved `1180 × 780` inner size plus the
standard window frame. Intermediate geometry is not persisted.

## Automated checks

```text
Android: 70 passed, 0 failed
PC:      81 passed, 0 failed, 1 ignored
cargo fmt --check: passed
```

Desktop checks include `decoded_source_reaches_the_spectrum_tap` (synthetic
sine) and `a_real_wav_reaches_the_spectrum_tap`, which decodes
`Starter Music/Aurora Drift/01 - Glass Horizon.wav` through `PlaybackSource`
and `EqSource` and asserts non-zero peak and low-band energy.

Final artifacts:

```text
base/app/Lilt-0.2.2-debug.apk         25,144,408 bytes  (versionCode 4)
dist/Lilt-0.2.2-win64/Lilt.exe        12,732,416 bytes  (PE subsystem 2)
dist/Lilt-0.2.2-win64-portable.zip    18,695,612 bytes
```

## Known limits

- The visualizer is a compact bar strip, not a full-screen shader/particle
  system. It intentionally stays cheap on low-end phones.
- The low-band glow reuses the same 16-value snapshot as the bars; it is a
  halo/pulse, not a dense particle field.
- Android uses the system animator scale for reduced motion. Desktop reads the
  Windows client-area animation preference.
- The mini-player expansion is Windows-only and animates the native window
  geometry; other platforms simply show the main window at its saved bounds.
- The screenshots use generated placeholder covers where the test tracks have no
  embedded artwork; the colour extraction path is the same one used for real
  covers.
