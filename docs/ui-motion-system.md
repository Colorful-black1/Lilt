# Lilt UI motion system

This document adapts the web-oriented brief in `docs/UI-美化.md` to the two
native stacks that are actually in the repository.

## Stack and scope

| Surface | Stack | Animation tool | Audio path |
| --- | --- | --- | --- |
| Windows desktop | Rust, `eframe`/`egui` 0.31 | `Context::animate_*`, `ui.data` frame state, painter transforms, native window geometry tween | Rodio + Symphonia, EQ source tap |
| Android | Kotlin, Jetpack Compose (Material 3) | Compose `animate*AsState`, `Animatable`, `AnimatedContent`, `AnimatedVisibility`, `graphicsLayer` | Media3 ExoPlayer with a pass-through audio processor |

There is no web frontend, PWA or `AudioContext`. The native equivalents are used
instead of adding a JavaScript animation library. Neither build has a new
animation dependency.

The current implementation targets:

- one full-window now-playing surface on desktop and one full-screen player on
  Android;
- the lyrics-first player and the immersive lyrics sheet;
- the Android mini player and queue bar;
- library album grid/list switching, stagger entrances and tab transitions;
- desktop page fade-through and now-playing entrance;
- the native mini-player → full-window expansion on Windows;
- a real decoded-audio spectrum and low-band glow on both platforms.

## Motion tokens

The numeric ranges follow the brief, tightened for controls that are used often.

| Token | Android | Desktop | Used for |
| --- | --- | --- | --- |
| Press | 90 ms | 90 ms | play button, custom sliders, favourite pop |
| Fast | 160 ms | 160 ms | icon cross-fade, lyrics emphasis |
| Standard | 220 ms | 220 ms | list/tab content, title/artist change |
| Emphasized | 320 ms | 320 ms | player page entry, drawers |
| Page fade | 340 ms NavHost | 200 ms fade-through | page/detail changes |
| Player entrance | 320 ms | 320 ms fade + 12 px rise | now-playing surface |
| Mini expand | 230 ms slide | 260 ms native geometry | mini → full player |
| Backdrop | 700 ms | 700 ms | cover-derived colour change |
| Breath | 15.6 s round trip | 12 s round trip | very slow cover scale while playing |
| Toast | 160 ms in / 160 ms out | 160 ms in / 160 ms out | one-line feedback above the transport |

Curves:

- Entering/exiting: strong ease-out (`cubic-bezier(0.23, 1, 0.32, 1)`).
- Moving between states: strong ease-in-out (`0.77, 0, 0.175, 1`).
- Continuous drift: linear sine phase.
- Press/gesture: short spring, damping near 0.88; no exaggerated bounce.
- Desktop page fade and window expand use cubic ease-out.

## Motion decisions

Each animation has to pass the frequency gate in
`animate`: 100+/day actions stay instant, frequent actions get only
near-imperceptible feedback, occasional surfaces can use standard motion, and
continuous atmosphere belongs only to the playback surfaces.

| Element | Purpose | Decision |
| --- | --- | --- |
| Play/pause icon | state indication | 160 ms cross-fade/scale; no bounce |
| Press on play button | feedback | 90 ms scale to 0.92 |
| Favourite heart | state indication | one 0.78 → 1.16 → 1.0 pop, favourite only |
| Cover on player | state indication / atmosphere | 1.2 % breath while playing; returns to 1.0 on pause |
| Backdrop | spatial consistency | 700 ms colour interpolation; 28 s low-amplitude drift |
| Album change | preventing a jarring change | 380 ms cover cross-fade, 220 ms title slide |
| Lyrics line | state indication | 160–220 ms emphasis and 1.03 scale; never a fake timeline |
| Page navigation | spatial consistency | 320 ms slide/fade on Android; 200 ms background fade-through on desktop |
| Album grid entrance | delight, first view only | 30 ms stagger up to 12 cards, 220 ms fade + 10 px rise |
| Mini player | spatial consistency | slide/fade/expand, 230 ms |
| Queue sheet | spatial consistency | Material 3 bottom-sheet motion |

Deliberately not animated:

- keyboard shortcuts and the command-like controls;
- every list row on every scroll;
- every text or border on hover;
- the search results list on each keystroke (it updates immediately);
- modal content, which already uses the platform's own dialog animation.

## Desktop transitions

Desktop shares one native viewport, so page changes cannot slide a second page
in from the side. Instead, `ui::shell` hashes the current page, detail page and
folder path once per frame. When that location changes, the new page is laid out
immediately and a background scrim fades from 232/255 alpha to zero over 200 ms.
The top bar, sidebar and player bar stay still, which makes the content area
read as one surface changing rather than a hard cut.

The now-playing surface has its own entrance. For 320 ms it fades in from the
deep cover colour while the content rises 12 px and the cover starts at 96 % of
its normal size. The area's built-in `fade_in` is disabled so the page below can
never show through the player during the entrance.

The Windows mini player expands into the full window with a native geometry
tween. The main window starts at the mini player's position at the smallest
legal desktop size and grows to its saved bounds over 260 ms using
`SetWindowPos`. Intermediate geometry is not written to settings. If Win32
refuses the move, or reduced motion is on, the full window simply appears at its
saved bounds.

## Cover colour extraction

Desktop reads the embedded cover once, samples at most 8 000 pixels, quantises
them into 512 buckets and keeps the most useful saturated bucket. Android does
the same at 56 × 56. The resulting hue is used for a dark base, deep background,
tint and glow. A deterministic generated palette is used when a file has no
embedded art. The previous colours are interpolated toward the new ones rather
than snapped.

The cover art is still the only source of colour; no network image, album
metadata service or random hue generator is involved.

## Audio visualizer

The visualizer is not a decorative `Math.random()` animation.

- **Desktop:** `EqSource` feeds the processed left channel into a 16-band
  Goertzel filter bank. The audio thread publishes a smoothed snapshot at about
  40 Hz; the UI reads atomics.
- **Android:** a `BaseAudioProcessor` sits inside the normal `DefaultAudioSink`.
  It copies every PCM frame through unchanged and analyses the left channel.
  No microphone or output-mix capture is used and no `RECORD_AUDIO` permission
  is required. The spectrum snapshot is published at about 40 Hz.
- Pausing stops pulling samples, so the last frame freezes. Changing songs
  clears the bands. The analysis is skipped entirely when the setting is off.
- The first three bands (60, 90 and 130 Hz) also drive the cover halo and the
  background light pulse. The signal is smoothed with a fast attack and a slow
  release, so bass hits bloom and then settle instead of flickering.
- The glow is disabled with the visualizer switch and does not run under
  reduced motion.
- The setting lives in **Playback → Audio visualizer** on Android and
  **Settings → General → Audio** on desktop.

## Reduced motion

- Android reads `Settings.Global.ANIMATOR_DURATION_SCALE` through
  `LocalReduceMotion`. Continuous breath/background drift is disabled and the
  entrance/slide distances are skipped while short fades remain.
- Windows reads `SPI_GETCLIENTAREAANIMATION`. The breathing cover and drifting
  background stop; the page fade and the mini-player geometry tween are skipped
  entirely, so navigation is immediate.
- No UI information depends on motion. Every control is still visible and
  readable when animation is off.

## Performance rules

- Android animates `graphicsLayer` transforms and alpha, not layout size or
  padding. The custom seek bar measures once and draws on `Canvas`.
- The Android player reserves the tallest normal lyric/title height, so a
  wrapping lyric changes text only and never moves the transport.
- Desktop paints gradients and cover shadows directly; it schedules 16 ms
  repaints only while the now-playing page, a page fade or the window expand is
  active.
- The spectrum sink does a tiny per-sample filter; it never allocates in the
  audio callback.
- The background is a full-screen Canvas/egui painter but uses only a handful of
  radial gradients; no per-pixel shader is required.
- The low-band glow reads the same 16-value snapshot as the bars; it adds no
  extra audio analysis.
