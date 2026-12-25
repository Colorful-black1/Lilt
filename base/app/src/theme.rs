use crate::model::{Accent, ThemeMode, ThemePack};
use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
    Visuals,
};
use std::sync::Arc;

/// Local wall-clock minute, used by the Day/Night theme. The target reads
/// `k_i_dstt` (default 360 = 06:00) and `k_i_dedt` (default 1079 = 17:59).
#[cfg(windows)]
pub fn local_minute_of_day() -> u32 {
    #[repr(C)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }

    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }

    let mut time = SystemTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        milliseconds: 0,
    };
    // SAFETY: GetLocalTime writes one SYSTEMTIME into the pointer we own.
    unsafe { GetLocalTime(&mut time) };
    time.hour as u32 * 60 + time.minute as u32
}

#[cfg(not(windows))]
pub fn local_minute_of_day() -> u32 {
    // Portable fallback: UTC. The desktop target of this rebuild is Windows,
    // where the target's local-time rule is reproduced above.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    ((secs / 60) % (24 * 60)) as u32
}

#[derive(Clone, Copy, Debug)]
pub struct Density {
    pub item_gap: f32,
    pub button_pad: f32,
    pub sidebar_w: f32,
    pub content_pad: f32,
}

impl Density {
    pub fn for_pack(pack: ThemePack) -> Self {
        match pack {
            ThemePack::Classic => Self {
                item_gap: 10.0,
                button_pad: 11.0,
                sidebar_w: 216.0,
                content_pad: 24.0,
            },
            ThemePack::Genshin => Self {
                item_gap: 11.0,
                button_pad: 12.0,
                sidebar_w: 216.0,
                content_pad: 26.0,
            },
            ThemePack::Zzz => Self {
                item_gap: 8.0,
                button_pad: 10.0,
                sidebar_w: 216.0,
                content_pad: 20.0,
            },
            ThemePack::Neon => Self {
                item_gap: 10.0,
                button_pad: 11.0,
                sidebar_w: 216.0,
                content_pad: 24.0,
            },
            ThemePack::Soft => Self {
                item_gap: 12.0,
                button_pad: 12.0,
                sidebar_w: 216.0,
                content_pad: 28.0,
            },
            ThemePack::Custom => Self {
                item_gap: 10.0,
                button_pad: 11.0,
                sidebar_w: 216.0,
                content_pad: 24.0,
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub pack: ThemePack,
    pub density: Density,
    pub radius_s: u8,
    pub radius_m: u8,
    pub radius_l: u8,
    pub radius_cover: u8,
    pub radius_card: u8,
    pub radius_panel: u8,
    pub bg: Color32,
    pub bg_alt: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface_low: Color32,
    pub surface_hi: Color32,
    pub surface_highest: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub secondary: Color32,
    pub accent: Color32,
    pub accent_hi: Color32,
    pub accent_lo: Color32,
    pub accent_soft: Color32,
    pub accent_dim: Color32,
    pub on_accent: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub danger: Color32,
}

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb(
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
    )
}

/// Fractional opacity helper matching the prototype's `rgba(hex, alpha)` tokens.
fn alpha_of(color: Color32, opacity: f32) -> Color32 {
    with_alpha(color, (opacity * 255.0).round() as u8)
}

/// `(radius_s, radius_m, radius_l, radius_cover, radius_card, radius_panel)`.
fn r1_radii(pack: ThemePack) -> (u8, u8, u8, u8, u8, u8) {
    match pack {
        ThemePack::Classic => (8, 12, 18, 16, 16, 20),
        ThemePack::Genshin => (8, 12, 18, 14, 16, 20),
        ThemePack::Zzz => (0, 2, 4, 0, 4, 6),
        ThemePack::Neon => (10, 16, 24, 20, 20, 24),
        ThemePack::Soft => (10, 16, 24, 20, 20, 26),
        ThemePack::Custom => (10, 16, 22, 18, 18, 24),
    }
}

/// Classic R1 gradient stops for the dark accents (`aMeta.hi` / `aMeta.lo`).
fn accent_meta_hi_lo(accent: Accent) -> (Color32, Color32) {
    match accent {
        Accent::Ember => (rgb(0xF7C9A1), rgb(0xD08B57)),
        Accent::Sage => (rgb(0xB9E4D3), rgb(0x6AA88E)),
        Accent::Cobalt => (rgb(0xB5CBF5), rgb(0x5E88D2)),
        Accent::Rose => (rgb(0xF3BFC8), rgb(0xC4687A)),
        Accent::Gold => (rgb(0xF2D99E), rgb(0xBD9647)),
        Accent::Violet => (rgb(0xD0C5FA), rgb(0x8A76D4)),
    }
}

/// Unified six-accent table shared by PC and Android R1 (`r1Palette` `aMeta`).
pub fn accent_color(accent: Accent, dark: bool) -> Color32 {
    if dark {
        match accent {
            Accent::Ember => rgb(0xEAA574),
            Accent::Sage => rgb(0x8ECDB4),
            Accent::Cobalt => rgb(0x86ABEE),
            Accent::Rose => rgb(0xE795A3),
            Accent::Gold => rgb(0xDEBB6E),
            Accent::Violet => rgb(0xB4A4F4),
        }
    } else {
        match accent {
            Accent::Ember => rgb(0xB7532E),
            Accent::Sage => rgb(0x2F6F5C),
            Accent::Cobalt => rgb(0x3B62A3),
            Accent::Rose => rgb(0xA84462),
            Accent::Gold => rgb(0x8A6518),
            Accent::Violet => rgb(0x624BB0),
        }
    }
}

struct R1Surfaces {
    bg: Color32,
    bg_alt: Color32,
    sidebar: Color32,
    surface: Color32,
    surface_low: Color32,
    surface_hi: Color32,
    surface_highest: Color32,
    text: Color32,
    muted: Color32,
    faint: Color32,
    secondary: Color32,
    pack_accent: Option<Color32>,
    on_accent: Option<Color32>,
}

impl Palette {
    pub fn new(mode: ThemeMode, accent: Accent, system_dark: bool, daylight: bool) -> Self {
        Self::build_r1(
            ThemePack::Classic,
            mode,
            accent,
            system_dark,
            daylight,
        )
    }

    pub fn radius(&self, r: u8) -> CornerRadius {
        CornerRadius::same(r)
    }

    /// Resolve an R1 skin on top of the Classic light/dark rules. Classic keeps
    /// Light/Dark/Black/Day-Night/System (with `Black` polarity only on Classic);
    /// named packs carry their own fixed polarity, surfaces, shape and density.
    pub fn for_pack(
        pack: ThemePack,
        mode: ThemeMode,
        accent: Accent,
        system_dark: bool,
        daylight: bool,
    ) -> Self {
        Self::build_r1(pack, mode, accent, system_dark, daylight)
    }

    fn build_r1(
        pack: ThemePack,
        mode: ThemeMode,
        accent_choice: Accent,
        system_dark: bool,
        daylight: bool,
    ) -> Self {
        let classic_resolved = match mode {
            ThemeMode::Light => ThemeMode::Light,
            ThemeMode::Dark => ThemeMode::Dark,
            ThemeMode::Black => ThemeMode::Black,
            ThemeMode::DayNight => {
                if daylight {
                    ThemeMode::Light
                } else {
                    ThemeMode::Dark
                }
            }
            ThemeMode::System => {
                if system_dark {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                }
            }
        };
        let resolved = match pack {
            ThemePack::Classic => classic_resolved,
            ThemePack::Genshin | ThemePack::Soft => ThemeMode::Light,
            ThemePack::Zzz | ThemePack::Neon | ThemePack::Custom => ThemeMode::Dark,
        };
        let dark = matches!(resolved, ThemeMode::Dark | ThemeMode::Black);
        let is_black = pack == ThemePack::Classic && resolved == ThemeMode::Black;

        let t = match pack {
            ThemePack::Classic if is_black => R1Surfaces {
                bg: rgb(0x050505),
                bg_alt: rgb(0x020202),
                sidebar: rgb(0x080808),
                surface: rgb(0x0E0E10),
                surface_low: rgb(0x0A0A0C),
                surface_hi: rgb(0x17171B),
                surface_highest: rgb(0x1E1E23),
                text: rgb(0xF5F3EE),
                muted: rgb(0xA6A8AE),
                faint: rgb(0x858892),
                secondary: rgb(0x8ECDB4),
                pack_accent: None,
                on_accent: None,
            },
            ThemePack::Classic if dark => R1Surfaces {
                bg: rgb(0x0F1114),
                bg_alt: rgb(0x0B0D10),
                sidebar: rgb(0x12151A),
                surface: rgb(0x171A20),
                surface_low: rgb(0x13161B),
                surface_hi: rgb(0x20252E),
                surface_highest: rgb(0x272D38),
                text: rgb(0xF5F3EE),
                muted: rgb(0xA6A8AE),
                faint: rgb(0x858892),
                secondary: rgb(0x8ECDB4),
                pack_accent: None,
                on_accent: None,
            },
            ThemePack::Classic => R1Surfaces {
                bg: rgb(0xF5F4F0),
                bg_alt: rgb(0xEEEDE8),
                sidebar: rgb(0xF0EFEA),
                surface: rgb(0xFCFBF8),
                surface_low: rgb(0xF7F6F2),
                surface_hi: rgb(0xECEAE4),
                surface_highest: rgb(0xE3E0D8),
                text: rgb(0x1D2025),
                muted: rgb(0x5B606A),
                faint: rgb(0x6E737D),
                secondary: rgb(0x3F7A67),
                pack_accent: None,
                on_accent: None,
            },
            ThemePack::Genshin => R1Surfaces {
                bg: rgb(0xF3EDE2),
                bg_alt: rgb(0xECE4D5),
                sidebar: rgb(0xEFE7D9),
                surface: rgb(0xFBF7EE),
                surface_low: rgb(0xF7F1E6),
                surface_hi: rgb(0xEFE5D3),
                surface_highest: rgb(0xE7DAC3),
                text: rgb(0x3D352B),
                muted: rgb(0x655B4C),
                faint: rgb(0x786C5B),
                secondary: rgb(0xB89138),
                pack_accent: Some(rgb(0x286E6A)),
                on_accent: Some(rgb(0xFFFDF7)),
            },
            ThemePack::Zzz => R1Surfaces {
                bg: rgb(0x14140F),
                bg_alt: rgb(0x0D0D09),
                sidebar: rgb(0x181812),
                surface: rgb(0x1E1E18),
                surface_low: rgb(0x181812),
                surface_hi: rgb(0x282820),
                surface_highest: rgb(0x323229),
                text: rgb(0xF4F2E6),
                muted: rgb(0xB5B19C),
                faint: rgb(0x8C8878),
                secondary: rgb(0xFF5A36),
                pack_accent: Some(rgb(0xF5E04A)),
                on_accent: Some(rgb(0x14140F)),
            },
            ThemePack::Neon => R1Surfaces {
                bg: rgb(0x120E1C),
                bg_alt: rgb(0x0B0812),
                sidebar: rgb(0x161124),
                surface: rgb(0x1C172B),
                surface_low: rgb(0x171223),
                surface_hi: rgb(0x28203E),
                surface_highest: rgb(0x342A4D),
                text: rgb(0xF6F3FF),
                muted: rgb(0xB3ACC9),
                faint: rgb(0x8F87A8),
                secondary: rgb(0x45D6E8),
                pack_accent: Some(rgb(0xF45BB6)),
                on_accent: Some(rgb(0x1A0F18)),
            },
            ThemePack::Soft => R1Surfaces {
                bg: rgb(0xF7F6F2),
                bg_alt: rgb(0xEFEEE8),
                sidebar: rgb(0xF2F1EC),
                surface: rgb(0xFDFCFA),
                surface_low: rgb(0xF8F7F3),
                surface_hi: rgb(0xECEAE3),
                surface_highest: rgb(0xE2DFD5),
                text: rgb(0x333840),
                muted: rgb(0x5E6470),
                faint: rgb(0x737985),
                secondary: rgb(0xC69464),
                pack_accent: Some(rgb(0x4F7A63)),
                on_accent: Some(rgb(0xFFFFFF)),
            },
            ThemePack::Custom => R1Surfaces {
                bg: rgb(0x10161E),
                bg_alt: rgb(0x0B1017),
                sidebar: rgb(0x121A24),
                surface: rgb(0x17212D),
                surface_low: rgb(0x141D28),
                surface_hi: rgb(0x22303F),
                surface_highest: rgb(0x2B3B4E),
                text: rgb(0xF6F4EE),
                muted: rgb(0xB8C1CC),
                faint: rgb(0x99A5B4),
                secondary: rgb(0x7FD6C3),
                pack_accent: None,
                on_accent: None,
            },
        };

        let surface = t.surface;
        let raw_accent = t.pack_accent.unwrap_or_else(|| accent_color(accent_choice, dark));
        let accent = ensure_contrast(raw_accent, surface, 4.5);
        let on_accent = match t.on_accent {
            Some(preferred) if contrast_ratio(preferred, accent) >= 4.5 => preferred,
            _ => on_accent_ink(accent),
        };

        let (meta_hi, meta_lo) = accent_meta_hi_lo(accent_choice);
        let (accent_hi, accent_lo) = if pack == ThemePack::Classic {
            if dark {
                (meta_hi, meta_lo)
            } else {
                (mix(accent, Color32::WHITE, 0.18), mix(accent, Color32::BLACK, 0.16))
            }
        } else {
            (mix(accent, Color32::WHITE, 0.22), mix(accent, Color32::BLACK, 0.2))
        };

        let primary_container = alpha_of(accent, if dark { 0.22 } else { 0.16 });
        let container_bg = composite_on(primary_container, surface);
        let on_primary_container = ensure_contrast(
            if dark {
                mix(accent, Color32::WHITE, 0.45)
            } else {
                accent
            },
            container_bg,
            4.5,
        );

        // Secondary text stays legible on page, card and raised fills, with
        // `muted` keeping its >= 6:1 floor and `faint` above `muted` contrast.
        let text_bgs = [t.bg, surface, t.surface_hi];
        let muted = ensure_contrast_on_all(t.muted, &text_bgs, 6.0);
        let faint = ensure_contrast_on_all(t.faint, &text_bgs, 4.6);

        let ink = rgb(0x1D2025);
        let border = if dark {
            alpha_of(t.text, if pack == ThemePack::Zzz { 0.22 } else { 0.085 })
        } else if pack == ThemePack::Genshin {
            rgb(0xDED3BD)
        } else {
            alpha_of(ink, 0.11)
        };
        let border_strong = if dark {
            alpha_of(t.text, if pack == ThemePack::Zzz { 0.42 } else { 0.18 })
        } else if pack == ThemePack::Genshin {
            rgb(0xC9B99A)
        } else {
            alpha_of(ink, 0.20)
        };

        let (radius_s, radius_m, radius_l, radius_cover, radius_card, radius_panel) =
            r1_radii(pack);
        let good = if dark { rgb(0x8FD6A0) } else { rgb(0x2F7A52) };

        Palette {
            dark,
            pack,
            density: Density::for_pack(pack),
            radius_s,
            radius_m,
            radius_l,
            radius_cover,
            radius_card,
            radius_panel,
            bg: t.bg,
            bg_alt: t.bg_alt,
            sidebar: t.sidebar,
            surface,
            surface_low: t.surface_low,
            surface_hi: t.surface_hi,
            surface_highest: t.surface_highest,
            border,
            border_strong,
            text: t.text,
            muted,
            faint,
            secondary: t.secondary,
            accent,
            accent_hi,
            accent_lo,
            accent_soft: alpha_of(accent, if dark { 0.17 } else { 0.13 }),
            accent_dim: alpha_of(accent, if dark { 0.08 } else { 0.06 }),
            on_accent,
            primary_container,
            on_primary_container,
            good: ensure_contrast(good, surface, 4.5),
            warn: if dark { rgb(0xF0C36A) } else { rgb(0x8A6413) },
            danger: if dark { rgb(0xF28B8B) } else { rgb(0xB43434) },
        }
    }

    pub fn stroke(&self, width: f32) -> Stroke {
        Stroke::new(width, self.border)
    }
}

/// The one colour the favourite heart uses when a song is liked. It sits
/// outside the accent system on purpose: a heart reads as "liked" by its red
/// fill, the same way the emoji does, so the state is legible whatever accent
/// or theme pack the user picked.
pub const FAVORITE_RED: Color32 = Color32::from_rgb(0xE8, 0x32, 0x3C);

pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}

fn srgb_channel_luminance(value: u8) -> f32 {
    let value = value as f32 / 255.0;
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// WCAG 2.x relative luminance of an opaque colour.
pub fn relative_luminance(color: Color32) -> f32 {
    0.2126 * srgb_channel_luminance(color.r())
        + 0.7152 * srgb_channel_luminance(color.g())
        + 0.0722 * srgb_channel_luminance(color.b())
}

/// WCAG 2.x contrast ratio between two opaque colours, from 1:1 to 21:1.
pub fn contrast_ratio(foreground: Color32, background: Color32) -> f32 {
    let first = relative_luminance(foreground);
    let second = relative_luminance(background);
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

fn opaque_rgb(color: Color32) -> Color32 {
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    Color32::from_rgb(r, g, b)
}

/// Composites a (possibly translucent) `foreground` over `background` using
/// Porter-Duff source-over on `Color32`'s premultiplied channels. The result
/// over an opaque `background` is the exact opaque colour the screen shows.
pub fn composite_on(foreground: Color32, background: Color32) -> Color32 {
    let inv_alpha = 1.0 - foreground.a() as f32 / 255.0;
    let channel = |f: u8, b: u8| (f as f32 + b as f32 * inv_alpha).round().clamp(0.0, 255.0) as u8;
    let out_a = (foreground.a() as f32 + background.a() as f32 * inv_alpha)
        .round()
        .clamp(0.0, 255.0) as u8;
    Color32::from_rgba_premultiplied(
        channel(foreground.r(), background.r()),
        channel(foreground.g(), background.g()),
        channel(foreground.b(), background.b()),
        out_a,
    )
}

/// Best-contrast ink for icons/glyphs on an accent fill: R1 `#1C1410` or `#FFF8F0`.
pub fn on_accent_ink(accent: Color32) -> Color32 {
    let dark_ink = rgb(0x1C1410);
    let light_ink = rgb(0xFFF8F0);
    if contrast_ratio(dark_ink, accent) >= contrast_ratio(light_ink, accent) {
        dark_ink
    } else {
        light_ink
    }
}

/// Nudges `color` toward whichever of `#FFFFFF` / `#000000` can reach a higher
/// maximum contrast on `background`, via binary search (~28 steps) for the
/// smallest mix factor that reaches `min_ratio`. Already-compliant colours are
/// returned unchanged. If even pure ink cannot reach `min_ratio`, returns the
/// pure ink with the highest achievable contrast.
pub fn ensure_contrast(color: Color32, background: Color32, min_ratio: f32) -> Color32 {
    let color = opaque_rgb(color);
    let background = opaque_rgb(background);
    if contrast_ratio(color, background) >= min_ratio {
        return color;
    }
    let white = Color32::WHITE;
    let black = Color32::BLACK;
    let target = if contrast_ratio(white, background) >= contrast_ratio(black, background) {
        white
    } else {
        black
    };
    if contrast_ratio(target, background) < min_ratio {
        return target;
    }
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..28 {
        let mid = (lo + hi) * 0.5;
        if contrast_ratio(mix(color, target, mid), background) >= min_ratio {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    mix(color, target, hi)
}

/// Multi-background counterpart of [`ensure_contrast`]: finds the minimum mix
/// toward white or black that clears `min_ratio` on every background in
/// `backgrounds`. Used for secondary text and wallpaper-derived tokens so they
/// stay readable on both the page and card fills.
fn ensure_contrast_on_all(
    color: Color32,
    backgrounds: &[Color32],
    min_ratio: f32,
) -> Color32 {
    let color = opaque_rgb(color);
    let backgrounds: Vec<Color32> = backgrounds.iter().map(|bg| opaque_rgb(*bg)).collect();
    let clears = |candidate: Color32| {
        backgrounds
            .iter()
            .all(|background| contrast_ratio(candidate, *background) >= min_ratio)
    };
    if clears(color) {
        return color;
    }
    let min_ratio_for = |target: Color32| {
        backgrounds
            .iter()
            .map(|background| contrast_ratio(target, *background))
            .fold(f32::INFINITY, f32::min)
    };
    let white = Color32::WHITE;
    let black = Color32::BLACK;
    let target = if min_ratio_for(white) >= min_ratio_for(black) {
        white
    } else {
        black
    };
    if !clears(target) {
        return target;
    }
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..28 {
        let mid = (lo + hi) * 0.5;
        if clears(mix(color, target, mid)) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    mix(color, target, hi)
}

/// Ensures a wallpaper accent keeps at least 4.5:1 against `backgrounds` and
/// against its own `on_accent` ink while shifting its hue as little as possible.
fn wallpaper_safe_accent(accent: Color32, backgrounds: &[Color32]) -> Color32 {
    let base = opaque_rgb(accent);
    let ok = |candidate: Color32| {
        backgrounds
            .iter()
            .all(|bg| contrast_ratio(candidate, *bg) >= 4.5)
            && contrast_ratio(on_accent_ink(candidate), candidate) >= 4.5
    };
    if ok(base) {
        return base;
    }
    const STEPS: u32 = 64;
    let mut best: Option<(u32, Color32)> = None;
    for target in [Color32::WHITE, Color32::BLACK] {
        for step in 1..=STEPS {
            let candidate = mix(base, target, step as f32 / STEPS as f32);
            if ok(candidate) {
                if best.map_or(true, |(best_step, _)| step < best_step) {
                    best = Some((step, candidate));
                }
                break;
            }
        }
    }
    match best {
        Some((_, color)) => color,
        None => ensure_contrast_on_all(base, backgrounds, 4.5),
    }
}

pub fn display_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

/// Serif display face used by the Teyvat player page, where the design calls
/// for a score/scroll feel. Falls back to the normal display family when no
/// serif font is installed.
pub fn serif_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("serif".into()))
}

pub fn body_font(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut body: Option<Vec<u8>> = None;
    let mut display: Option<Vec<u8>> = None;
    let mut cjk: Option<Vec<u8>> = None;
    let mut hangul: Option<Vec<u8>> = None;
    let mut serif: Option<Vec<u8>> = None;

    let candidates = [
        (
            "C:/Windows/Fonts/segoeui.ttf",
            "C:/Windows/Fonts/seguisb.ttf",
            "C:/Windows/Fonts/Deng.ttf",
            "C:/Windows/Fonts/malgun.ttf",
            "C:/Windows/Fonts/simsun.ttc",
        ),
        (
            "/System/Library/Fonts/Supplemental/Avenir Next.ttc",
            "/System/Library/Fonts/Supplemental/Avenir Next.ttc",
            "/System/Library/Fonts/PingFang.ttc",
            "/System/Library/Fonts/AppleSDGothicNeo.ttc",
            "/System/Library/Fonts/Supplemental/Songti.ttc",
        ),
        (
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc",
        ),
    ];
    for (body_path, display_path, cjk_path, hangul_path, serif_path) in candidates {
        if let Ok(bytes) = std::fs::read(body_path) {
            body = Some(bytes);
        }
        if let Ok(bytes) = std::fs::read(display_path) {
            display = Some(bytes);
        }
        if let Ok(bytes) = std::fs::read(cjk_path) {
            cjk = Some(bytes);
        }
        // Noto Sans CJK already covers Hangul, so skip re-reading the same
        // collection on Linux. Windows and macOS use a separate Korean font.
        if hangul_path != cjk_path {
            if let Ok(bytes) = std::fs::read(hangul_path) {
                hangul = Some(bytes);
            }
        }
        if let Ok(bytes) = std::fs::read(serif_path) {
            serif = Some(bytes);
        }
        if body.is_some() {
            break;
        }
    }
    if serif.is_none() {
        for path in [
            "C:/Windows/Fonts/simsun.ttc",
            "C:/Windows/Fonts/Songti.ttc",
            "/System/Library/Fonts/Supplemental/Songti.ttc",
            "/usr/share/fonts/opentype/noto/NotoSerifCJK-Regular.ttc",
        ] {
            if let Ok(bytes) = std::fs::read(path) {
                serif = Some(bytes);
                break;
            }
        }
    }
    if hangul.is_none() {
        for path in [
            "C:/Windows/Fonts/malgun.ttf",
            "C:/Windows/Fonts/gulim.ttc",
            "C:/Windows/Fonts/batang.ttc",
            "/System/Library/Fonts/AppleSDGothicNeo.ttc",
            "/System/Library/Fonts/Supplemental/AppleGothic.ttf",
        ] {
            if let Ok(bytes) = std::fs::read(path) {
                hangul = Some(bytes);
                break;
            }
        }
    }
    if body.is_none() && cjk.is_none() && hangul.is_none() {
        return;
    }

    if let Some(bytes) = body {
        fonts
            .font_data
            .insert("body".to_owned(), Arc::new(FontData::from_owned(bytes)));
    }
    if let Some(bytes) = display {
        fonts
            .font_data
            .insert("display".to_owned(), Arc::new(FontData::from_owned(bytes)));
    }
    if let Some(bytes) = cjk {
        fonts
            .font_data
            .insert("cjk".to_owned(), Arc::new(FontData::from_owned(bytes)));
    }
    if let Some(bytes) = hangul {
        fonts
            .font_data
            .insert("hangul".to_owned(), Arc::new(FontData::from_owned(bytes)));
    }
    if let Some(bytes) = serif {
        fonts
            .font_data
            .insert("serif".to_owned(), Arc::new(FontData::from_owned(bytes)));
    }

    let mut proportional = Vec::new();
    if fonts.font_data.contains_key("body") {
        proportional.push("body".to_owned());
    }
    if fonts.font_data.contains_key("cjk") {
        proportional.push("cjk".to_owned());
    }
    if fonts.font_data.contains_key("hangul") {
        proportional.push("hangul".to_owned());
    }
    if proportional.is_empty() {
        proportional = fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
    }
    fonts
        .families
        .insert(FontFamily::Proportional, proportional.clone());

    let mut display_family = Vec::new();
    if fonts.font_data.contains_key("display") {
        display_family.push("display".to_owned());
    } else {
        display_family.extend(proportional.clone());
    }
    if fonts.font_data.contains_key("cjk") {
        display_family.push("cjk".to_owned());
    }
    if fonts.font_data.contains_key("hangul") {
        display_family.push("hangul".to_owned());
    }
    fonts
        .families
        .insert(FontFamily::Name("display".into()), display_family);

    let mut serif_family = Vec::new();
    if fonts.font_data.contains_key("serif") {
        serif_family.push("serif".to_owned());
    } else {
        serif_family.extend(proportional.clone());
    }
    if fonts.font_data.contains_key("cjk") {
        serif_family.push("cjk".to_owned());
    }
    if fonts.font_data.contains_key("hangul") {
        serif_family.push("hangul".to_owned());
    }
    fonts
        .families
        .insert(FontFamily::Name("serif".into()), serif_family);

    let mut mono = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    if fonts.font_data.contains_key("cjk") {
        mono.push("cjk".to_owned());
    }
    if fonts.font_data.contains_key("hangul") {
        mono.push("hangul".to_owned());
    }
    fonts.families.insert(FontFamily::Monospace, mono);

    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &egui::Context, palette: Palette) {
    // egui 0.37 keeps separate styles for the light and dark theme. Lilt
    // derives every colour from its own palette, so both slots receive the
    // same style; otherwise the native theme preference could switch to an
    // unstyled default halfway through a pack change.
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.text_styles = [
        (TextStyle::Heading, display_font(22.0)),
        (TextStyle::Body, body_font(13.0)),
        (TextStyle::Monospace, FontId::monospace(12.0)),
        (TextStyle::Button, body_font(12.5)),
        (TextStyle::Small, body_font(11.0)),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(palette.density.item_gap, palette.density.item_gap);
    style.spacing.button_padding = egui::vec2(palette.density.button_pad, 6.0);
    style.spacing.interact_size = egui::vec2(30.0, 30.0);
    style.spacing.slider_width = 150.0;
    style.spacing.slider_rail_height = 3.0;
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;
    style.visuals = Visuals::dark();
    style.visuals.dark_mode = palette.dark;
    // Every custom-painted row, card, chip and icon button is clickable; a
    // pointing hand is the one affineance signal egui does not add for us.
    style.visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);
    style.visuals.override_text_color = Some(palette.text);
    style.visuals.panel_fill = palette.bg;
    style.visuals.window_fill = palette.surface;
    style.visuals.extreme_bg_color = palette.surface_hi;
    style.visuals.faint_bg_color = palette.surface_hi;
    style.visuals.code_bg_color = palette.surface_hi;
    style.visuals.selection.bg_fill = palette.accent_soft;
    style.visuals.selection.stroke = Stroke::new(1.0, palette.accent);
    style.visuals.hyperlink_color = palette.accent;
    style.visuals.window_stroke = Stroke::new(1.0, palette.border);
    style.visuals.window_corner_radius = CornerRadius::same(palette.radius_l);
    style.visuals.window_shadow = egui::epaint::Shadow::NONE;
    style.visuals.popup_shadow = egui::epaint::Shadow::NONE;

    let radius = CornerRadius::same(palette.radius_m);
    style.visuals.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    style.visuals.widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
    style.visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text);
    style.visuals.widgets.noninteractive.corner_radius = radius;
    style.visuals.widgets.inactive.bg_fill = palette.surface_hi;
    style.visuals.widgets.inactive.weak_bg_fill = palette.surface_hi;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border);
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text);
    style.visuals.widgets.inactive.corner_radius = radius;
    style.visuals.widgets.hovered.bg_fill = palette.accent_dim;
    style.visuals.widgets.hovered.weak_bg_fill = palette.accent_soft;
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.border_strong);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text);
    style.visuals.widgets.hovered.corner_radius = radius;
    style.visuals.widgets.active.bg_fill = palette.accent_soft;
    style.visuals.widgets.active.weak_bg_fill = palette.accent_soft;
    style.visuals.widgets.active.bg_stroke = Stroke::new(1.0, palette.accent);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, palette.text);
    style.visuals.widgets.active.corner_radius = radius;
    style.visuals.widgets.open.bg_fill = palette.surface_hi;
    style.visuals.widgets.open.weak_bg_fill = palette.surface_hi;
    style.visuals.widgets.open.bg_stroke = Stroke::new(1.0, palette.border_strong);
    style.visuals.widgets.open.fg_stroke = Stroke::new(1.0, palette.text);
    style.visuals.widgets.open.corner_radius = radius;
    style.animation_time = 0.12;
    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style_of(egui::Theme::Light, style);
}

#[derive(Clone, Copy, Debug)]
pub struct CoverPalette {
    pub base: Color32,
    pub deep: Color32,
    pub tint: Color32,
    pub glow: Color32,
    pub ink: Color32,
    pub stripe: Color32,
}

fn hash_str(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    hash
}

fn hsv(h: f32, s: f32, v: f32) -> Color32 {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    Color32::from_rgb(
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

/// Extracts a muted, dark-friendly palette from RGBA cover pixels. The cover
/// can be any size; sampling is capped so switching albums never stalls the UI.
pub fn cover_palette_from_image(pixels: &[u8], accent: Color32) -> Option<CoverPalette> {
    let count = pixels.len() / 4;
    if count == 0 {
        return None;
    }
    let step = (count / 8_000).max(1);
    let mut counts = [0u32; 512];
    let mut sum_r = [0u64; 512];
    let mut sum_g = [0u64; 512];
    let mut sum_b = [0u64; 512];
    for index in (0..count).step_by(step) {
        let offset = index * 4;
        let alpha = pixels[offset + 3];
        if alpha < 160 {
            continue;
        }
        let r = pixels[offset];
        let g = pixels[offset + 1];
        let b = pixels[offset + 2];
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        if max < 20 || min > 242 || max - min < 8 {
            continue;
        }
        let bucket = ((r as usize >> 5) << 6) | ((g as usize >> 5) << 3) | (b as usize >> 5);
        counts[bucket] += 1;
        sum_r[bucket] += r as u64;
        sum_g[bucket] += g as u64;
        sum_b[bucket] += b as u64;
    }

    let mut best = None;
    let mut best_score = 0.0f32;
    for bucket in 0..counts.len() {
        if counts[bucket] == 0 {
            continue;
        }
        let count = counts[bucket] as f32;
        let r = sum_r[bucket] as f32 / count;
        let g = sum_g[bucket] as f32 / count;
        let b = sum_b[bucket] as f32 / count;
        let (_, saturation, value) = rgb_to_hsv(r, g, b);
        let score = count * (0.35 + saturation) * (0.55 + value * 0.65);
        if score > best_score {
            best_score = score;
            best = Some((r, g, b, counts[bucket]));
        }
    }
    let (r, g, b, seen) = best?;
    if seen < 4 {
        return None;
    }
    let (hue, saturation, _) = rgb_to_hsv(r, g, b);
    let saturation = saturation.max(0.16);
    Some(CoverPalette {
        base: hsv(hue, saturation * 0.62, 0.22),
        deep: hsv(hue, saturation * 0.72, 0.09),
        tint: hsv(hue, saturation * 0.72, 0.84),
        glow: mix(
            hsv((hue + 24.0) % 360.0, saturation * 0.64, 0.70),
            accent,
            0.26,
        ),
        ink: Color32::from_rgb(0xF7, 0xF2, 0xE9),
        stripe: with_alpha(Color32::from_rgb(0xFF, 0xFF, 0xFF), 26),
    })
}

/// Builds a complete Custom palette from a wallpaper's RGBA pixels. Dark
/// wallpapers get a deep glass shell; light wallpapers keep dark ink on a
/// tinted paper shell. Shape and density match the Custom pack.
pub fn palette_from_wallpaper(pixels: &[u8]) -> Option<Palette> {
    let count = pixels.len() / 4;
    if count == 0 {
        return None;
    }
    let step = (count / 4_000).max(1);
    let mut luma = 0.0f32;
    let mut seen = 0u32;
    for index in (0..count).step_by(step) {
        let offset = index * 4;
        if pixels[offset + 3] < 160 {
            continue;
        }
        let r = pixels[offset] as f32 / 255.0;
        let g = pixels[offset + 1] as f32 / 255.0;
        let b = pixels[offset + 2] as f32 / 255.0;
        luma += 0.2126 * r + 0.7152 * g + 0.0722 * b;
        seen += 1;
    }
    if seen == 0 {
        return None;
    }
    let average = luma / seen as f32;
    let cover = cover_palette_from_image(pixels, Color32::WHITE)
        .unwrap_or_else(|| cover_palette("wallpaper", Color32::WHITE, average < 0.5));
    let light = average > 0.55;
    let (bg, surface, sidebar, text, accent) = if light {
        (
            mix(Color32::from_rgb(0xF7, 0xF6, 0xF2), cover.tint, 0.08),
            mix(Color32::WHITE, cover.tint, 0.03),
            mix(Color32::from_rgb(0xF7, 0xF6, 0xF2), cover.tint, 0.05),
            Color32::from_rgb(0x2B, 0x27, 0x23),
            mix(cover.tint, Color32::BLACK, 0.28),
        )
    } else {
        (
            cover.deep,
            cover.base,
            mix(cover.deep, Color32::WHITE, 0.03),
            cover.ink,
            cover.tint,
        )
    };
    let surface_hi = mix(
        surface,
        if light {
            Color32::BLACK
        } else {
            Color32::WHITE
        },
        0.06,
    );
    let dark = !light;
    let bg_alt = if dark {
        mix(bg, Color32::BLACK, 0.18)
    } else {
        mix(bg, Color32::BLACK, 0.04)
    };
    let surface_low = mix(surface, bg, if dark { 0.5 } else { 0.35 });
    let surface_highest = mix(
        surface_hi,
        if dark { Color32::WHITE } else { Color32::BLACK },
        if dark { 0.05 } else { 0.035 },
    );
    // The derived wallpaper palette has no hand-picked secondary tokens, so
    // clamp them to the same readability floor as the named packs.
    let text_bgs = [bg, surface, surface_hi];
    let muted = ensure_contrast_on_all(mix(text, bg, 0.42), &text_bgs, 6.0);
    let faint = ensure_contrast_on_all(mix(text, bg, 0.62), &text_bgs, 4.6);
    let accent = wallpaper_safe_accent(accent, &[bg, surface]);
    let primary_container = alpha_of(accent, if dark { 0.22 } else { 0.16 });
    let container_bg = composite_on(primary_container, surface);
    let on_primary_container = ensure_contrast(
        if dark {
            mix(accent, Color32::WHITE, 0.45)
        } else {
            accent
        },
        container_bg,
        4.5,
    );
    let (radius_s, radius_m, radius_l, radius_cover, radius_card, radius_panel) =
        r1_radii(ThemePack::Custom);
    let good = if dark { rgb(0x8FD6A0) } else { rgb(0x2F7A52) };
    Some(Palette {
        dark,
        pack: ThemePack::Custom,
        density: Density::for_pack(ThemePack::Custom),
        radius_s,
        radius_m,
        radius_l,
        radius_cover,
        radius_card,
        radius_panel,
        bg,
        bg_alt,
        sidebar,
        surface,
        surface_low,
        surface_hi,
        surface_highest,
        border: if dark {
            alpha_of(text, 0.085)
        } else {
            alpha_of(rgb(0x1D2025), 0.11)
        },
        border_strong: if dark {
            alpha_of(text, 0.18)
        } else {
            alpha_of(rgb(0x1D2025), 0.20)
        },
        text,
        muted,
        faint,
        secondary: mix(cover.glow, text, 0.18),
        accent,
        accent_hi: if dark {
            mix(accent, Color32::WHITE, 0.22)
        } else {
            mix(accent, Color32::WHITE, 0.18)
        },
        accent_lo: if dark {
            mix(accent, Color32::BLACK, 0.2)
        } else {
            mix(accent, Color32::BLACK, 0.16)
        },
        accent_soft: alpha_of(accent, if dark { 0.17 } else { 0.13 }),
        accent_dim: alpha_of(accent, if dark { 0.08 } else { 0.06 }),
        on_accent: on_accent_ink(accent),
        primary_container,
        on_primary_container,
        good: ensure_contrast(good, surface, 4.5),
        warn: if dark { rgb(0xF0C36A) } else { rgb(0x8A6413) },
        danger: if dark { rgb(0xF28B8B) } else { rgb(0xB43434) },
    })
}

fn rgb_to_hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let r = r / 255.0;
    let g = g / 255.0;
    let b = b / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= f32::EPSILON {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let saturation = if max <= f32::EPSILON {
        0.0
    } else {
        delta / max
    };
    (hue.rem_euclid(360.0), saturation, max)
}

pub fn cover_palette(seed: &str, accent: Color32, dark: bool) -> CoverPalette {
    let hash = hash_str(seed);
    let hue = (hash % 360) as f32;
    let hue2 = (hue + 38.0 + ((hash >> 9) % 40) as f32) % 360.0;
    let base = hsv(hue, 0.32, if dark { 0.20 } else { 0.24 });
    let deep = hsv(hue, 0.42, if dark { 0.11 } else { 0.14 });
    let tint = hsv(hue2, 0.58, if dark { 0.82 } else { 0.68 });
    let glow = mix(tint, accent, 0.35);
    CoverPalette {
        base,
        deep,
        tint,
        glow,
        ink: Color32::from_rgb(0xF7, 0xF2, 0xE9),
        stripe: with_alpha(Color32::from_rgb(0xFF, 0xFF, 0xFF), 26),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dominant_cover_colour_keeps_its_hue() {
        let mut pixels = Vec::new();
        for _ in 0..128 {
            pixels.extend_from_slice(&[225, 104, 36, 255]);
        }
        let palette = cover_palette_from_image(&pixels, Color32::WHITE).expect("palette");
        assert!(palette.tint.r() > palette.tint.b());
        assert!(palette.base.r() < palette.tint.r());
    }

    #[test]
    fn an_empty_or_flat_cover_falls_back_to_none() {
        assert!(cover_palette_from_image(&[], Color32::WHITE).is_none());
        let grey = [128u8, 128, 128, 255].repeat(64);
        assert!(cover_palette_from_image(&grey, Color32::WHITE).is_none());
    }

    #[test]
    fn contrast_ratio_matches_wcag_reference_values() {
        let white = Color32::from_rgb(0xFF, 0xFF, 0xFF);
        let black = Color32::from_rgb(0, 0, 0);
        assert!((contrast_ratio(white, black) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(white, white) - 1.0).abs() < 0.001);
        // #767676 on white is the canonical 4.54:1 example.
        let grey = Color32::from_rgb(0x76, 0x76, 0x76);
        assert!((contrast_ratio(grey, white) - 4.54).abs() < 0.05);
    }

    /// Every skin keeps normal secondary text readable: `muted` at 6:1 and
    /// `faint` at 4.5:1 against both the page and card fills, while `faint`
    /// stays the quieter of the two so the visual hierarchy is preserved.
    #[test]
    fn every_skin_keeps_secondary_text_readable() {
        for pack in ThemePack::ALL {
            for mode in [ThemeMode::Light, ThemeMode::Dark, ThemeMode::Black] {
                let palette = Palette::for_pack(pack, mode, Accent::Ember, false, true);
                for background in [palette.bg, palette.surface] {
                    let muted = contrast_ratio(palette.muted, background);
                    let faint = contrast_ratio(palette.faint, background);
                    assert!(
                        muted >= 6.0,
                        "{pack:?} {mode:?}: muted {muted:.2}:1 on {background:?}"
                    );
                    assert!(
                        faint >= 4.5,
                        "{pack:?} {mode:?}: faint {faint:.2}:1 on {background:?}"
                    );
                    assert!(
                        faint < muted,
                        "{pack:?} {mode:?}: faint must stay quieter than muted"
                    );
                }
            }
        }
    }

    fn wallpaper_pixels(colors: &[(u8, u8, u8)]) -> Vec<u8> {
        let mut pixels = Vec::new();
        for index in 0..256 {
            let (r, g, b) = colors[index % colors.len()];
            pixels.extend_from_slice(&[r, g, b, 255]);
        }
        pixels
    }

    #[test]
    fn wallpaper_palette_keeps_secondary_text_readable() {
        let light = wallpaper_pixels(&[(250, 246, 236), (206, 192, 168)]);
        let dark = wallpaper_pixels(&[(22, 27, 44), (62, 74, 96)]);
        for pixels in [light, dark] {
            let palette = palette_from_wallpaper(&pixels).expect("wallpaper palette");
            for background in [palette.bg, palette.surface] {
                assert!(contrast_ratio(palette.muted, background) >= 6.0);
                assert!(contrast_ratio(palette.faint, background) >= 4.5);
            }
        }
    }

    #[test]
    fn accent_color_matches_r1_hex_table() {
        let expected_dark = [
            (Accent::Ember, 0xEAA574),
            (Accent::Sage, 0x8ECDB4),
            (Accent::Cobalt, 0x86ABEE),
            (Accent::Rose, 0xE795A3),
            (Accent::Gold, 0xDEBB6E),
            (Accent::Violet, 0xB4A4F4),
        ];
        let expected_light = [
            (Accent::Ember, 0xB7532E),
            (Accent::Sage, 0x2F6F5C),
            (Accent::Cobalt, 0x3B62A3),
            (Accent::Rose, 0xA84462),
            (Accent::Gold, 0x8A6518),
            (Accent::Violet, 0x624BB0),
        ];
        for (accent, hex) in expected_dark {
            assert_eq!(accent_color(accent, true), rgb(hex), "{accent:?} dark");
        }
        for (accent, hex) in expected_light {
            assert_eq!(accent_color(accent, false), rgb(hex), "{accent:?} light");
        }
    }

    #[test]
    fn r1_palette_contrast_matrix() {
        let modes = [
            (ThemeMode::Light, false, true),
            (ThemeMode::Dark, false, true),
            (ThemeMode::Black, false, true),
            (ThemeMode::DayNight, false, true),
            (ThemeMode::DayNight, false, false),
            (ThemeMode::System, true, true),
            (ThemeMode::System, false, false),
        ];
        for pack in ThemePack::ALL {
            for (mode, system_dark, daylight) in modes {
                for accent_choice in Accent::ALL {
                    let p = Palette::for_pack(pack, mode, accent_choice, system_dark, daylight);
                    let ctx = format!("{pack:?} {mode:?} (sd={system_dark}, dl={daylight}) {accent_choice:?}");
                    assert_eq!(p.pack, pack, "{ctx}");
                    assert!(
                        contrast_ratio(p.accent, p.surface) >= 4.5,
                        "{ctx}: accent {:?} on surface {:?} = {:.2}",
                        p.accent,
                        p.surface,
                        contrast_ratio(p.accent, p.surface)
                    );
                    for bg in [p.surface, p.bg, p.surface_hi] {
                        assert!(
                            contrast_ratio(p.muted, bg) >= 4.5,
                            "{ctx}: muted on {bg:?} = {:.2}",
                            contrast_ratio(p.muted, bg)
                        );
                        assert!(
                            contrast_ratio(p.faint, bg) >= 4.5,
                            "{ctx}: faint on {bg:?} = {:.2}",
                            contrast_ratio(p.faint, bg)
                        );
                    }
                    assert!(
                        contrast_ratio(p.muted, p.surface) >= 6.0
                            && contrast_ratio(p.muted, p.bg) >= 6.0,
                        "{ctx}: muted keeps its 6:1 floor"
                    );
                    assert!(
                        contrast_ratio(p.text, p.surface) >= 7.0,
                        "{ctx}: text on surface = {:.2}",
                        contrast_ratio(p.text, p.surface)
                    );
                    assert!(
                        contrast_ratio(p.on_accent, p.accent) >= 4.5,
                        "{ctx}: on_accent {:?} on accent {:?} = {:.2}",
                        p.on_accent,
                        p.accent,
                        contrast_ratio(p.on_accent, p.accent)
                    );
                    assert!(
                        contrast_ratio(p.good, p.surface) >= 4.5,
                        "{ctx}: good on surface = {:.2}",
                        contrast_ratio(p.good, p.surface)
                    );
                    let container_bg = composite_on(p.primary_container, p.surface);
                    assert!(
                        contrast_ratio(p.on_primary_container, container_bg) >= 4.5,
                        "{ctx}: on_primary_container on container = {:.2}",
                        contrast_ratio(p.on_primary_container, container_bg)
                    );

                    if pack == ThemePack::Classic {
                        match mode {
                            ThemeMode::Light => {
                                assert!(!p.dark, "{ctx}: Classic light must not be dark")
                            }
                            ThemeMode::Dark => {
                                assert!(p.dark && p.bg == rgb(0x0F1114), "{ctx}: Classic dark bg")
                            }
                            ThemeMode::Black => {
                                assert!(p.dark && p.bg == rgb(0x050505), "{ctx}: Classic black bg")
                            }
                            ThemeMode::DayNight => assert_eq!(p.dark, !daylight, "{ctx}: DayNight"),
                            ThemeMode::System => assert_eq!(p.dark, system_dark, "{ctx}: System"),
                        }
                    } else {
                        assert_eq!(p.dark, pack.fixed_dark().unwrap(), "{ctx}: fixed polarity");
                    }
                }
            }
        }
    }

    #[test]
    fn r1_palette_matches_exact_tokens_and_shapes() {
        let dark = Palette::new(ThemeMode::Dark, Accent::Ember, false, true);
        assert_eq!(dark.pack, ThemePack::Classic);
        assert_eq!(dark.bg, rgb(0x0F1114));
        assert_eq!(dark.bg_alt, rgb(0x0B0D10));
        assert_eq!(dark.sidebar, rgb(0x12151A));
        assert_eq!(dark.surface, rgb(0x171A20));
        assert_eq!(dark.surface_low, rgb(0x13161B));
        assert_eq!(dark.surface_hi, rgb(0x20252E));
        assert_eq!(dark.surface_highest, rgb(0x272D38));
        assert_eq!(dark.text, rgb(0xF5F3EE));
        assert_eq!(dark.secondary, rgb(0x8ECDB4));
        assert_eq!(dark.accent, rgb(0xEAA574));
        assert_eq!(dark.accent_hi, rgb(0xF7C9A1));
        assert_eq!(dark.accent_lo, rgb(0xD08B57));
        assert_eq!(
            (dark.radius_s, dark.radius_m, dark.radius_l),
            (8, 12, 18)
        );
        assert_eq!(
            (dark.radius_cover, dark.radius_card, dark.radius_panel),
            (16, 16, 20)
        );
        assert_eq!(dark.density.item_gap, 10.0);
        assert_eq!(dark.density.content_pad, 24.0);
        assert_eq!(dark.density.sidebar_w, 216.0);

        let black = Palette::new(ThemeMode::Black, Accent::Violet, false, false);
        assert_eq!(black.bg, rgb(0x050505));
        assert_eq!(black.bg_alt, rgb(0x020202));
        assert_eq!(black.surface, rgb(0x0E0E10));
        assert_eq!(black.surface_low, rgb(0x0A0A0C));
        assert_eq!(black.surface_highest, rgb(0x1E1E23));
        assert_eq!(black.accent, rgb(0xB4A4F4));

        let light = Palette::new(ThemeMode::Light, Accent::Cobalt, false, true);
        assert_eq!(light.bg, rgb(0xF5F4F0));
        assert_eq!(light.surface, rgb(0xFCFBF8));
        assert_eq!(light.surface_low, rgb(0xF7F6F2));
        assert_eq!(light.surface_hi, rgb(0xECEAE4));
        assert_eq!(light.surface_highest, rgb(0xE3E0D8));
        assert_eq!(light.text, rgb(0x1D2025));
        assert_eq!(light.secondary, rgb(0x3F7A67));
        assert_eq!(light.accent, rgb(0x3B62A3));

        let genshin = Palette::for_pack(
            ThemePack::Genshin,
            ThemeMode::Black,
            Accent::Ember,
            false,
            false,
        );
        assert!(!genshin.dark);
        assert_eq!(genshin.bg, rgb(0xF3EDE2));
        assert_eq!(genshin.surface, rgb(0xFBF7EE));
        assert_eq!(genshin.surface_low, rgb(0xF7F1E6));
        assert_eq!(genshin.surface_highest, rgb(0xE7DAC3));
        assert_eq!(genshin.accent, rgb(0x286E6A));
        assert_eq!(genshin.on_accent, rgb(0xFFFDF7));
        assert_eq!(genshin.secondary, rgb(0xB89138));
        assert_eq!(
            (
                genshin.radius_s,
                genshin.radius_m,
                genshin.radius_l,
                genshin.radius_cover,
                genshin.radius_card,
                genshin.radius_panel
            ),
            (8, 12, 18, 14, 16, 20)
        );

        let zzz = Palette::for_pack(ThemePack::Zzz, ThemeMode::Light, Accent::Sage, true, true);
        assert!(zzz.dark);
        assert_eq!(zzz.bg, rgb(0x14140F));
        assert_eq!(zzz.surface, rgb(0x1E1E18));
        assert_eq!(zzz.accent, rgb(0xF5E04A));
        assert_eq!(zzz.on_accent, rgb(0x14140F));
        assert_eq!(zzz.secondary, rgb(0xFF5A36));
        assert_eq!(zzz.border.a(), (0.22_f32 * 255.0).round() as u8);
        assert_eq!(zzz.border_strong.a(), (0.42_f32 * 255.0).round() as u8);
        assert_eq!(
            (
                zzz.radius_s,
                zzz.radius_m,
                zzz.radius_l,
                zzz.radius_cover,
                zzz.radius_card,
                zzz.radius_panel
            ),
            (0, 2, 4, 0, 4, 6)
        );

        let neon = Palette::for_pack(ThemePack::Neon, ThemeMode::Light, Accent::Gold, false, true);
        assert!(neon.dark);
        assert_eq!(neon.bg, rgb(0x120E1C));
        assert_eq!(neon.surface, rgb(0x1C172B));
        assert_eq!(neon.accent, rgb(0xF45BB6));
        assert_eq!(neon.on_accent, rgb(0x1A0F18));
        assert_eq!(neon.secondary, rgb(0x45D6E8));

        let soft = Palette::for_pack(ThemePack::Soft, ThemeMode::Dark, Accent::Rose, true, false);
        assert!(!soft.dark);
        assert_eq!(soft.bg, rgb(0xF7F6F2));
        assert_eq!(soft.surface, rgb(0xFDFCFA));
        assert_eq!(soft.accent, rgb(0x4F7A63));
        assert_eq!(soft.on_accent, rgb(0xFFFFFF));
        assert_eq!(soft.secondary, rgb(0xC69464));
        assert_eq!(
            (
                soft.radius_cover,
                soft.radius_card,
                soft.radius_panel
            ),
            (20, 20, 26)
        );

        let custom = Palette::for_pack(
            ThemePack::Custom,
            ThemeMode::Light,
            Accent::Cobalt,
            false,
            true,
        );
        assert!(custom.dark);
        assert_eq!(custom.bg, rgb(0x10161E));
        assert_eq!(custom.bg_alt, rgb(0x0B1017));
        assert_eq!(custom.sidebar, rgb(0x121A24));
        assert_eq!(custom.surface, rgb(0x17212D));
        assert_eq!(custom.surface_low, rgb(0x141D28));
        assert_eq!(custom.surface_hi, rgb(0x22303F));
        assert_eq!(custom.surface_highest, rgb(0x2B3B4E));
        assert_eq!(custom.text, rgb(0xF6F4EE));
        assert_eq!(custom.secondary, rgb(0x7FD6C3));
        assert_eq!(custom.accent, accent_color(Accent::Cobalt, true));
        assert_eq!(
            (
                custom.radius_s,
                custom.radius_m,
                custom.radius_l,
                custom.radius_cover,
                custom.radius_card,
                custom.radius_panel
            ),
            (10, 16, 22, 18, 18, 24)
        );
    }

    #[test]
    fn ensure_contrast_and_on_accent_ink_behave() {
        let accent = rgb(0xEAA574);
        assert_eq!(ensure_contrast(accent, rgb(0x171A20), 4.5), accent);
        let pushed = ensure_contrast(rgb(0x777777), rgb(0x6E6E6E), 4.5);
        assert!(contrast_ratio(pushed, rgb(0x6E6E6E)) >= 4.5);
        let pushed_light = ensure_contrast(rgb(0x888888), rgb(0x999999), 4.5);
        assert!(contrast_ratio(pushed_light, rgb(0x999999)) >= 4.5);

        assert_eq!(on_accent_ink(accent), rgb(0x1C1410));
        assert_eq!(on_accent_ink(rgb(0x286E6A)), rgb(0xFFF8F0));

        assert_eq!(composite_on(rgb(0xFFFFFF), rgb(0x000000)), rgb(0xFFFFFF));
        assert_eq!(composite_on(with_alpha(rgb(0x000000), 0), rgb(0xFFFFFF)), rgb(0xFFFFFF));
        let half_white = composite_on(with_alpha(rgb(0xFFFFFF), 128), rgb(0x000000));
        assert!((half_white.r() as i32 - 128).abs() <= 1);
        assert_eq!(half_white.a(), 255);
    }

    #[test]
    fn wallpaper_palette_fills_r1_tokens_with_contrast() {
        for colors in [
            &[(250, 246, 236), (206, 192, 168)][..],
            &[(22, 27, 44), (62, 74, 96)][..],
            &[(120, 118, 126), (96, 104, 120)][..],
            &[(210, 110, 70), (170, 90, 60)][..],
        ] {
            let pixels = wallpaper_pixels(colors);
            let p = palette_from_wallpaper(&pixels).expect("wallpaper palette");
            assert_eq!(p.pack, ThemePack::Custom);
            assert_eq!(
                (p.radius_s, p.radius_m, p.radius_l),
                (10, 16, 22)
            );
            assert_eq!((p.radius_cover, p.radius_card, p.radius_panel), (18, 18, 24));
            assert_eq!(p.density.sidebar_w, 216.0);
            assert_eq!(p.density.item_gap, 10.0);
            assert_eq!(p.density.content_pad, 24.0);
            assert!(contrast_ratio(p.accent, p.surface) >= 4.5);
            assert!(contrast_ratio(p.accent, p.bg) >= 4.5);
            assert!(contrast_ratio(p.on_accent, p.accent) >= 4.5);
            assert!(contrast_ratio(p.text, p.surface) >= 7.0);
            assert!(contrast_ratio(p.on_primary_container, composite_on(p.primary_container, p.surface)) >= 4.5);
        }
    }
}
