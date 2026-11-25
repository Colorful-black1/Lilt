# Sorting, playback queue and settings categories

This check covers the 0.2.2 follow-up that did not change the version:

- Pinyin collation for Chinese song, artist, album and folder names on both
  platforms.
- A sort menu on the PC and Android folder pages.
- The Android playback-queue button and bottom sheet.
- Grouped settings pages on both platforms.

The version remains `0.2.2` / Android `versionCode 4`. The visual-polish work
was intentionally deferred to a separate branch.

## Results

```text
PC:      cargo test                80 passed, 0 failed, 1 ignored
Android: testDebugUnitTest         69 passed, 0 failed
         assembleDebug             BUILD SUCCESSFUL
```

Android was checked on an API 35 emulator at 1080×2400 and at
720×1280 / 320 dpi (360×640 dp). The queue sheet, queue bar, settings root and
settings subpages did not overlap the navigation bar.

PC was captured at 1280×800 with the settings and folder pages.

## Artifacts

```text
base/app/Lilt-0.2.2-debug.apk         25,144,408 bytes  (versionCode 4)
dist/Lilt-0.2.2-win64/Lilt.exe        12,670,464 bytes  (PE subsystem 2)
dist/Lilt-0.2.2-win64-portable.zip    18,680,796 bytes
```

APK signing certificate:

```text
ebcf9f4e362e8b6b4a8617b47b185071c5f92641eb6094e0e271ba6e1718da57
```

## Screenshots

| File | What it shows |
|---|---|
| `01-android-folder-sort-menu.png` | Android folder sort menu with title, artist, album, duration, date, plays, last played, track and file name |
| `02-android-folder-sort-button.png` | Android folder page with the sort entry beside “Tracks here” |
| `03-android-library-az-queue.png` | Library list with the A-Z rail and the playback-queue bar |
| `04-android-queue-sheet.png` | Bottom sheet with a 38-track queue and current row highlighted |
| `05-android-queue-edit.png` | Queue edit mode with move-up, move-down and remove actions |
| `06-android-queue-compact.png` | Queue sheet at 360×640 dp |
| `07-android-settings-categories.png` | Android settings root categories |
| `08-android-settings-general.png` | General page: theme, accent and language |
| `09-android-settings-playback.png` | Playback page: audio, lock screen and queues |
| `10-android-settings-about.png` | About page with current version and Check for updates |
| `11-pc-folder-sort.png` | PC folder page with the sort selector |
| `12-pc-settings-general.png` | PC settings categories and General content |
| `13-pc-settings-about.png` | PC About category with Check for updates |
| `14-android-settings-compact.png` | Android settings categories at 360×640 dp |

## Notes

- Chinese text uses full pinyin keys, not only first-letter buckets. The first
  letter is used only by the A-Z rail. Polyphonic characters use the pinyin
  library's default reading.
- PC uses the `pinyin` crate; Android uses `pinyin4j`. Both fall back to the
  original character when no reading is available.
- The folder sort menu reuses the existing library sort preference instead of
  introducing a second setting.
- Queue reordering and removal change the live Media3 queue. Named queues keep
  their saved order until the user saves or edits them explicitly.
- The queue button is present on folder/library lists and on album, artist and
  playlist detail pages. Opening the sheet does not start playback.
