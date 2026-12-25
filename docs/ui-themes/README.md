# Lilt UI themes

Shared theme tokens for Lilt's six theme packs. `tokens.json` is synced with the
native Baseline palette values in `base/app/src/theme.rs` (`Palette::for_pack` and
`Density::for_pack`). For the **proposal** R1 "Lilt Soundfield" semantic tokens,
palette mappings and component/migration specs, see
`prototypes/ui-lab/design-tokens.json` and `prototypes/ui-lab/DESIGN-SYSTEM.md`.

Token sync note (2026-12-25): `muted`/`faint` text colors and `sidebarW` (208) /
Classic `content_pad` (26) were realigned to the native WCAG-AA contrast values in
`theme.rs` (`classic.faint`, `genshin.muted/faint`, `zzz.faint`, `neon.muted/faint`,
`soft.muted/faint`).

## Packs

| id | name | polarity | desktop | Android |
| --- | --- | --- | --- | --- |
| `classic` | Lilt 原味 / Classic | Light/Dark/Black/Day-Night/System | existing `ThemeMode` | existing theme |
| `genshin` | 提瓦特 / Teyvat | light | implemented | implemented |
| `zzz` | 新艾利都 / New Eridu | dark | implemented | implemented |
| `neon` | 霓虹 · NEON | dark | implemented | implemented |
| `soft` | 简约 · 轻松 / Soft | light | implemented | implemented |
| `custom` | 自定义 · 我的壁纸 / My Wallpaper | derived from wallpaper | implemented (wallpaper + palette) | implemented (wallpaper + sampled accent) |

## Theme sources

The `genshin` and `zzz` packs are independent visual interpretations inspired by
HoYoverse's *Genshin Impact* and *Zenless Zone Zero*. Their displayed names
(提瓦特 / Teyvat and 新艾利都 / New Eridu) are used as place-name labels; the
implementation contains no original game artwork, fonts, icons or text. All
related names and trademarks belong to HoYoverse. Lilt is an unofficial project
and is not affiliated with or endorsed by HoYoverse. The other packs are
original Lilt designs. See the repository-level `NOTICE.md` for details.

## Desktop implementation

| File | Role |
| --- | --- |
| `base/app/src/model.rs` | `ThemePack`, `Settings.theme_pack`, `Settings.custom_theme_image` |
| `base/app/src/theme.rs` | `Palette::for_pack`, `Density`, `palette_from_wallpaper`, serif display face |
| `base/app/src/ui/skin.rs` | per-pack background/decoration painter |
| `base/app/src/ui/player_theme.rs` | now-playing skin: backdrop, cover aura, spectrum and transport colours |
| `base/app/src/ui/title_bar.rs` | borderless theme-aware caption bar and window controls |
| `base/app/src/ui/pages.rs` | Appearance -> theme pack cards, wallpaper picker |
| `base/app/src/app.rs` | palette switching, custom wallpaper load/apply |
| `base/app/src/ui/shell.rs` | density-aware sidebar/content padding, skin hook |

Custom wallpaper files are copied into `%APPDATA%\Lilt\themes\custom-wallpaper.<ext>`
on Windows; the path is stored in `Settings.custom_theme_image`.

## Player skin

`ui/player_theme.rs` keeps the player page's extra decoration separate from the
quiet library shell:

| Pack | Player surface | Spectrum |
| --- | --- | --- |
| Classic | cover-derived deep glass, same immersive backdrop as before | ember / warm highlight |
| Teyvat (提瓦特) | parchment, gold corner rules, serif display | deep teal → jade → gold |
| New Eridu (新艾利都) | black backdrop with hazard strips and hard shadows | amber → signal yellow → pale yellow |
| Neon | purple glass, aurora glow, grid and starfield | cyan → violet → pink |
| Soft | soft white page, no ornament | pale sage → deep green |
| Custom | wallpaper image with a readable wash and derived tint | wallpaper accent ramp |

The main window uses a custom caption bar instead of the native Windows one:
the app mark, title and window buttons are painted in the active pack's palette
and surface language, with a themed accent line or hazard strip. It stays
visible above the full-window player.

Surface fills follow one rule: only the `custom` pack with an image has a
translucent shell. `ui/skin.rs` paints the wallpaper once, in the background
layer, across the whole client area, and then

| Surface | Fill |
| --- | --- |
| Caption bar, top bar, navigation column, player bar | pack colour at `WALLPAPER_CHROME_WASH_*` alpha (150 dark / 202 light) |
| Page content | `palette.bg` at `WALLPAPER_CONTENT_WASH` (196) |
| Cards, dialogs, drawers | unchanged opaque `surface` |

Every other pack keeps its opaque surfaces, so this never changes their
contrast. The content wash is heavier than the chrome wash because rows and
lyrics need more contrast than mostly-empty bars.

The player page has no card frames around its cover, lyrics or transport areas:
all three float directly on one full-window theme backdrop, separated only by
spacing and the backdrop's own tint. Player lyric rows are theme-derived too:
the active row uses the pack accent, played rows a quiet ink tint and unplayed
rows the full pack ink, so light packs never inherit a white desktop-lyric
override. Opening the player cross-fades the whole overlay from the page
underneath; it never inserts a white entrance veil on light packs. Regular page
changes fade only the new page content, without a full-screen background scrim.
An uploaded Custom wallpaper is retained but painted only while the `custom`
pack is active; the other packs always use their own player surface. The
spectrum is painted from the real 16-band decoder tap with interpolated bars, a
three-stop vertical gradient,
per-bar glow, peak caps and a faint instrument baseline. The compact bottom
player bar keeps a thin, draggable seek line along its top edge; the full player
page keeps the wide seek row.
The mini bar and player dock share the same `widgets::transport_controls` row
and 44 px play/pause button, pinned to the same screen-bottom baseline.

## Android implementation

| File | Role |
| --- | --- |
| `.../ui/ThemePacks.kt` | `ThemePack`, pack `ColorScheme`s, custom wallpaper palette sampler |
| `.../ui/Theme.kt` | `LiltTheme(themePack, customWallpaper)` composition locals |
| `.../ui/ThemeBackground.kt` | root gradient / wallpaper / New Eridu hazard strip |
| `.../ui/PlayerArt.kt` | theme-aware player backdrop and gradient spectrum |
| `.../ui/SettingsScreen.kt` | theme pack pills, wallpaper picker and clear |
| `.../data/SettingsStore.kt` | `theme_pack` and `custom_theme_image` preferences |
| `.../data/Backup.kt` | `themePack` round-trips through backup JSON |

Android copies the chosen image to `filesDir/themes/custom-wallpaper.<ext>` and samples
a dominant accent from a 56 × 56 bitmap; the rest of the custom shell is dark glass.
The dark base is painted even when no wallpaper is set, so the dark Custom scheme can
never sit on the light Soft paper gradient. Choosing the pack without an image opens
the picker immediately, and `Clear` also returns the app to Lilt Classic.

Current native release QA captures for the theme packs are stored locally (gitignored)
in `base/app/checks/ui-html-lab/reference/pc/` (`50-theme-classic-light.png` through
`60-theme-custom-wallpaper.png`); selected compressed copies are bundled for offline review
in `prototypes/ui-lab/reference/pc/`, and interactive scenes `theme-*` live in `prototypes/ui-lab/`.

## Notes

- The desktop `Palette` remains `Copy`; the wallpaper texture is held separately
  in `LiltApp::custom_theme` so the existing render code keeps working.
- `Classic` keeps the old `ThemeMode` and `Accent` selectors; the five named
  packs have fixed polarity and their own accent colours.
- `density` controls item spacing, button padding and content padding. The
  desktop navigation column stays at 208 px for every pack so switching themes
  never shifts the page; component-specific hard-coded radii can be migrated
  incrementally.
