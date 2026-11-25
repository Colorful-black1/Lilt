# UI motion and audio visualizer check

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
  - quick actions stay above the gesture bar on a 1080 × 2400 phone.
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
  - play/pause call-to-action morph, lyric emphasis and animated
    spectrum strip;
  - **Settings → General → Audio → Audio visualizer** switch.

## Evidence

Android screenshots were captured from the debug APK on the Pixel API 35
emulator (`1080 × 2400`, density `420`). Desktop screenshots use the native
`--screenshot` path at `1180 × 780`.

| File | What it shows |
| --- | --- |
| `01-android-now-playing.png` | Playing state, cover breath, live bars, seek/transport and quick actions |
| `02-android-lyrics.png` | Immersive timed lyrics with current-line emphasis |
| `03-android-lyrics-empty.png` | No-match lyric state with retry, AI fallback and edit/import |
| `04-android-album-grid.png` | Two-column album grid, current-album border and play affordance |
| `05-android-settings-visualizer.png` | Audio visualizer switch and explanation |
| `06-pc-now-playing.png` | Desktop player with cover palette, motion controls and spectrum area |

## Automated checks

```text
Android: 69 passed, 0 failed
PC:      80 passed, 0 failed, 1 ignored
```

Desktop checks include `decoded_source_reaches_the_spectrum_tap`, which drives a
real sine source through `EqSource` and asserts a non-silent spectrum, plus
cover-palette extraction tests.

Final artifacts:

```text
base/app/Lilt-0.2.2-debug.apk         25,144,408 bytes  (versionCode 4)
dist/Lilt-0.2.2-win64/Lilt.exe        12,670,464 bytes  (PE subsystem 2)
dist/Lilt-0.2.2-win64-portable.zip    18,680,796 bytes
```

## Known limits

- The visualizer is a compact bar strip, not a full-screen shader/particle
  system. It intentionally stays cheap on low-end phones.
- Android uses the system animator scale for reduced motion. Desktop reads the
  Windows client-area animation preference.
- Page-to-page window morphs are Android-only; desktop still uses one native
  viewport and changes pages immediately.
- The screenshots use generated placeholder covers where the test tracks have no
  embedded artwork; the colour extraction path is the same one used for real
  covers.
