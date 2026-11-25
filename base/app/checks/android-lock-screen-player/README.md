# Android notification actions, lock-screen player and playback modes

This round adds the KuGou-style favourite and floating-lyrics actions to the
media notification, keeps the previous / play-pause / next group centred, adds
a full-screen player over the lock screen, and adds one playback-mode button
plus synced lyrics to that player. The current build is `0.2.2`
(Android `versionCode 4`); the first version of this round was `0.2.1`.

## Notification

- The media card shows **heart**, **previous**, **play/pause**, **next** and
  **词** controls.
- Android 13+ takes the two custom buttons from
  `MediaSession.setMediaButtonPreferences`; Android 12 and older use
  `LiltMediaNotificationProvider` with the order heart, previous, play/pause,
  next, 词. The compact view keeps only the three transport buttons.
- The heart reads and writes the same Room favourite state used by the library,
  the now-playing page and backups. The icon switches between outline and
  filled immediately.
- 词 toggles the existing floating-lyrics overlay. Without the
  display-over-other-apps permission the service shows a short explanation
  instead of silently doing nothing.

On the AOSP Android 15 emulator the system puts play/pause in its large button
and places the two custom actions next to the transport; the notification
action set and order are correct. Phones whose System UI uses the notification
action row (as in the reference screenshot) show the five actions in the
intended heart / previous / play / next / 词 order.

## Lock-screen player

- `LockScreenActivity` uses `showWhenLocked`, a separate task, and
  `excludeFromRecents`. It does not dismiss or bypass the secure keyguard.
- The layout has the date and clock, album-art background, centred cover,
  title/artist/album, a lyric window, draggable seek bar, and exactly centred
  previous/play-pause/next. The **heart** is on the left of the transport and
  the single **playback-mode** button is on the right; the title row no longer
  carries a heart, so the title is centred without a balancing spacer. This
  mirrors the in-app player and keeps the centre group balanced.
- The mode button cycles **in order → repeat all → repeat one → shuffle** on
  each tap. Its icon and label (`Order`, `Loop`, `One`, `Shuffle`; Chinese
  `顺序`, `列表`, `单曲`, `随机`) always describe the current mode, and the
  active mode uses the accent colour. Shuffle and repeat are exclusive; the
  choice is written to the same settings used by the app and the backup.
  `Player.shuffleModeEnabled` and `repeatMode` are updated on the shared Media3
  session, and the heart reads/writes the shared Room favourite state.
- Saved LRC lyrics appear between the title and the seek bar. The five-line
  window highlights the current line, keeps it in the middle, and slides up one
  line as playback advances. A long current line wraps to two lines and is
  measured before the window is positioned; when the lyric area is short, a
  three-line window is used so the controls never overflow.
- The lock screen only reads lyrics already saved in Room. It never starts an
  online lookup, records history or changes the lyric offset. Pausing or
  dragging the seek bar refreshes the highlighted line.
- The playback service starts it on `SCREEN_OFF`/`SCREEN_ON` when a track is
  loaded, playback is not idle/ended, the keyguard is locked, and
  **Settings → Playback → Lock screen → Show the player on the lock screen** is on.
- Swiping up, tapping the hint, or pressing back finishes the activity and
  reveals the system keyguard. Unlocking with the system (including
  fingerprint/face) is observed through `ACTION_USER_PRESENT` and a keyguard
  poll, and also closes the activity.
- The activity applies the status-bar and navigation-bar insets. It was tested
  with 3-button navigation and gesture navigation, and with a 720 × 1280
  override at 320 dpi (360 × 640 dp).
- Settings includes the switch, the overlay-permission hint, and a
  **Preview lock screen** action that works while the phone is unlocked. The
  switch is stored in the Android backup/restore settings.

## Evidence

Screenshots 04–08 and 10–14 document the earlier 0.2.1/0.2.2 lock-screen
flow and still show the old shuffle/repeat row. `09` and `15`–`22` were
refreshed for the final heart-left / single-mode-button layout.

| File | What it shows |
|---|---|
| `01-notification.png` | Media card with heart, transport and 词 |
| `02-notification-favorite.png` | Filled heart after tapping the notification action |
| `03-notification-lyrics.png` | Floating lyrics visible after the 词 action |
| `04-lock-screen-3button.png` | Lock-screen player with 3-button navigation |
| `05-lock-screen-gesture.png` | Lock-screen player with gesture navigation |
| `06-system-keyguard.png` | System keyguard after swiping up from the Lilt lock screen |
| `07-lock-screen-paused.png` | Pause action changes the button to play |
| `08-lock-screen-next.png` | Next track updates cover, title, favourite and duration |
| `09-lock-screen-controls.png` | Favourite, playback mode and seek from the lock screen |
| `10-settings-lock-screen.png` | Settings card, switch, permission hint and preview |
| `11-settings-preview.png` | Preview opened while the phone is unlocked |
| `12-settings-off.png` | Lock-screen switch turned off |
| `13-system-lock-screen-setting-off.png` | With the switch off, the system lock screen appears directly |
| `14-lock-screen-background.png` | Lilt lock screen appears while the launcher is the background app |
| `15-player-centered.png` | In-app previous / play / next exactly centred, heart on the left and mode button on the right |
| `16-lyrics-player-centered.png` | Full-screen lyrics transport exactly centred with the heart and mode button |
| `17-lock-screen-lyrics.png` | Five-line lyric window with the mode button in shuffle state |
| `18-lock-screen-lyrics-compact.png` | Three-line lyric window on a 360 × 640 dp screen, with the heart and mode button at the sides |
| `19-lock-screen-mode-loop.png` | Mode button in list-loop state on the lock-screen transport |
| `20-player-mode-loop.png` | In-app mode button in list-loop state, label and icon accent-coloured |
| `21-player-mode-one.png` | In-app mode button in single-loop state |
| `22-player-mode-shuffle.png` | In-app mode button in shuffle state |

## Verification

- Emulator: `lilt35`, Android 15 (API 35), 1080 × 2400 (physical), also tested
  with a 720 × 1280 / 320 dpi override (360 × 640 dp).
- The notification actions were confirmed with `dumpsys media_session`
  (`Favorite` / `Remove favorite` and `Floating lyrics` custom actions).
- The lock screen appeared with the app in the foreground and with the
  launcher in the background.
- With "Hello" playing from the launcher, the lock screen showed the saved LRC
  lines; the highlighted line advanced at 0:24, 0:33, 1:42, 2:41, 2:49,
  3:05 and 4:21. Seeking to 2:41 and pausing at 1:42 kept the correct line
  centred. The long line "I was wondering if after all these years you'd like
  to meet" wrapped to two lines without being clipped.
- Tapping the single mode button cycled Order → Loop → One → Shuffle and back
  to Order. The icon, short label and accent colour changed together, and the
  saved mode survived a force-stop/relaunch. The heart no longer sits next to
  the title; the bottom-left heart toggled the current song's Room favourite
  from the lock screen.
- The same heart-left / one-mode-button layout is used by the now-playing page
  and the full-screen lyrics transport, so no player screen keeps the heart in
  the top-right corner.
- A 720 × 1280 / 320 dpi override gave a 360 × 640 dp layout with a three-line
  window; the heart, mode button, clock, cover, title, lyrics, seek bar and
  transport all fit without overlap.
- `Settings → Playback → Lock screen` off: the system keyguard appears with no Lilt
  overlay. `Preview lock screen` still works.
- Upgraded over the earlier 0.2.2 install with `adb install -r -d`; the 38-song
  library, favourite state, queues and lyrics remained.
- The lock screen does not perform an online lyrics lookup; tracks without
  saved lyrics show "暂无歌词" until lyrics are added in the app.

```text
PC:      75 passed, 0 failed, 1 ignored
Android: 69 passed, 0 failed
```

```text
dist/Lilt-0.2.2-win64/Lilt.exe        12,661,248 bytes  (PE subsystem 2)
dist/Lilt-0.2.2-win64-portable.zip    18,675,300 bytes
base/app/Lilt-0.2.2-debug.apk         25,144,408 bytes
```
