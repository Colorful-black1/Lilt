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
                item_gap: 8.0,
                button_pad: 11.0,
                sidebar_w: 208.0,
                content_pad: 26.0,
            },
            ThemePack::Genshin => Self {
                item_gap: 10.0,
                button_pad: 12.0,
                sidebar_w: 208.0,
                content_pad: 28.0,
            },
            ThemePack::Zzz => Self {
                item_gap: 6.0,
                button_pad: 9.0,
                sidebar_w: 208.0,
                content_pad: 18.0,
            },
            ThemePack::Neon => Self {
                item_gap: 9.0,
                button_pad: 11.0,
                sidebar_w: 208.0,
                content_pad: 24.0,
            },
            ThemePack::Soft => Self {
                item_gap: 12.0,
                button_pad: 12.0,
                sidebar_w: 208.0,
                content_pad: 32.0,
            },
            ThemePack::Custom => Self {
                item_gap: 10.0,
                button_pad: 11.0,
                sidebar_w: 208.0,
                content_pad: 28.0,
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
    pub bg: Color32,
    pub bg_alt: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface_hi: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub accent_hi: Color32,
    pub accent_lo: Color32,
    pub accent_soft: Color32,
    pub accent_dim: Color32,
    pub on_accent: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub danger: Color32,
}

pub fn accent_color(accent: Accent, dark: bool) -> Color32 {
    if dark {
        match accent {
            Accent::Ember => Color32::from_rgb(0xEA, 0xA5, 0x74),
            Accent::Sage => Color32::from_rgb(0x8E, 0xCD, 0xB4),
            Accent::Rose => Color32::from_rgb(0xE7, 0x95, 0xA3),
            Accent::Cobalt => Color32::from_rgb(0x86, 0xAB, 0xEE),
            Accent::Gold => Color32::from_rgb(0xDE, 0xBB, 0x6E),
        }
    } else {
        match accent {
            Accent::Ember => Color32::from_rgb(0xB7, 0x53, 0x2E),
            Accent::Sage => Color32::from_rgb(0x40, 0x7D, 0x68),
            Accent::Rose => Color32::from_rgb(0xAE, 0x48, 0x5C),
            Accent::Cobalt => Color32::from_rgb(0x3B, 0x62, 0xA3),
            Accent::Gold => Color32::from_rgb(0x95, 0x71, 0x24),
        }
    }
}

impl Palette {
    pub fn new(mode: ThemeMode, accent: Accent, system_dark: bool, daylight: bool) -> Self {
        let resolved = match mode {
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
        let dark = matches!(resolved, ThemeMode::Dark | ThemeMode::Black);
        let accent_choice = accent;
        let accent = accent_color(accent, dark);
        // The prototype's ember gradient is intentionally warmer than a plain
        // white/black mix. Other accents derive the same two stops so every
        // theme keeps the same "lit from above" play button.
        let (accent_hi, accent_lo) = match (accent_choice, resolved) {
            (Accent::Ember, ThemeMode::Light) => (
                Color32::from_rgb(0xD9, 0x86, 0x68),
                Color32::from_rgb(0x8E, 0x3D, 0x22),
            ),
            (Accent::Ember, _) => (
                Color32::from_rgb(0xF7, 0xC9, 0xA1),
                Color32::from_rgb(0xD0, 0x8B, 0x57),
            ),
            (_, ThemeMode::Light) => (
                mix(accent, Color32::WHITE, 0.26),
                mix(accent, Color32::BLACK, 0.22),
            ),
            _ => (
                mix(accent, Color32::WHITE, 0.34),
                mix(accent, Color32::BLACK, 0.20),
            ),
        };
        match resolved {
            ThemeMode::Light => Palette {
                dark: false,
                pack: ThemePack::Classic,
                density: Density::for_pack(ThemePack::Classic),
                radius_s: 6,
                radius_m: 8,
                radius_l: 14,
                bg: Color32::from_rgb(0xF6, 0xF2, 0xEA),
                bg_alt: Color32::from_rgb(0xEF, 0xE9, 0xDE),
                sidebar: Color32::from_rgb(0xF1, 0xEC, 0xE3),
                surface: Color32::from_rgb(0xFB, 0xF8, 0xF2),
                surface_hi: Color32::from_rgb(0xEF, 0xE9, 0xDE),
                border: Color32::from_rgb(0xDC, 0xD3, 0xC4),
                border_strong: Color32::from_rgb(0xC9, 0xBD, 0xA9),
                text: Color32::from_rgb(0x1E, 0x1A, 0x16),
                // Both secondary text tokens keep WCAG AA for normal text on
                // the page and card fills: muted >= 6:1, faint >= 4.5:1.
                muted: Color32::from_rgb(0x5D, 0x55, 0x4D),
                faint: Color32::from_rgb(0x70, 0x69, 0x60),
                accent,
                accent_hi,
                accent_lo,
                accent_soft: with_alpha(accent, 26),
                accent_dim: with_alpha(accent, 12),
                on_accent: Color32::from_rgb(0xFF, 0xF8, 0xF0),
                good: Color32::from_rgb(0x3F, 0x6E, 0x58),
                warn: Color32::from_rgb(0x8A, 0x64, 0x13),
                danger: Color32::from_rgb(0xA8, 0x4A, 0x44),
            },
            ThemeMode::Black => Palette {
                dark: true,
                pack: ThemePack::Classic,
                density: Density::for_pack(ThemePack::Classic),
                radius_s: 6,
                radius_m: 8,
                radius_l: 14,
                bg: Color32::from_rgb(0x03, 0x03, 0x03),
                bg_alt: Color32::from_rgb(0x00, 0x00, 0x00),
                sidebar: Color32::from_rgb(0x00, 0x00, 0x00),
                surface: Color32::from_rgb(0x0A, 0x09, 0x08),
                surface_hi: Color32::from_rgb(0x14, 0x11, 0x10),
                border: Color32::from_rgb(0x21, 0x1D, 0x1A),
                border_strong: Color32::from_rgb(0x30, 0x2A, 0x26),
                text: Color32::from_rgb(0xF8, 0xF3, 0xEA),
                muted: Color32::from_rgb(0x9B, 0x92, 0x86),
                faint: Color32::from_rgb(0x80, 0x79, 0x70),
                accent,
                accent_hi,
                accent_lo,
                accent_soft: with_alpha(accent, 30),
                accent_dim: with_alpha(accent, 14),
                on_accent: Color32::from_rgb(0x1C, 0x14, 0x10),
                good: Color32::from_rgb(0x8E, 0xCD, 0xB4),
                warn: Color32::from_rgb(0xD9, 0xAE, 0x66),
                danger: Color32::from_rgb(0xE7, 0x95, 0x95),
            },
            _ => Palette {
                dark: true,
                pack: ThemePack::Classic,
                density: Density::for_pack(ThemePack::Classic),
                radius_s: 6,
                radius_m: 8,
                radius_l: 14,
                bg: Color32::from_rgb(0x0B, 0x0A, 0x09),
                bg_alt: Color32::from_rgb(0x08, 0x07, 0x06),
                sidebar: Color32::from_rgb(0x0B, 0x0A, 0x09),
                surface: Color32::from_rgb(0x13, 0x11, 0x10),
                surface_hi: Color32::from_rgb(0x1B, 0x18, 0x16),
                border: Color32::from_rgb(0x26, 0x22, 0x20),
                border_strong: Color32::from_rgb(0x35, 0x30, 0x2C),
                text: Color32::from_rgb(0xF8, 0xF3, 0xEA),
                muted: Color32::from_rgb(0xA3, 0x9A, 0x8E),
                faint: Color32::from_rgb(0x84, 0x7D, 0x73),
                accent,
                accent_hi,
                accent_lo,
                accent_soft: with_alpha(accent, 30),
                accent_dim: with_alpha(accent, 14),
                on_accent: Color32::from_rgb(0x1C, 0x14, 0x10),
                good: Color32::from_rgb(0x8E, 0xCD, 0xB4),
                warn: Color32::from_rgb(0xD9, 0xAE, 0x66),
                danger: Color32::from_rgb(0xE7, 0x95, 0x95),
            },
        }
    }

    pub fn radius(&self, r: u8) -> CornerRadius {
        CornerRadius::same(r)
    }

    /// Resolve a named skin on top of the Classic light/dark rules. Classic
    /// keeps the existing ThemeMode + Accent behaviour untouched; the five
    /// named packs carry their own fixed palette, shape and density.
    pub fn for_pack(
        pack: ThemePack,
        mode: ThemeMode,
        accent: Accent,
        system_dark: bool,
        daylight: bool,
    ) -> Self {
        let mut palette = Self::new(mode, accent, system_dark, daylight);
        palette.pack = pack;
        palette.density = Density::for_pack(pack);
        match pack {
            ThemePack::Classic => {}
            ThemePack::Genshin => {
                palette.dark = false;
                palette.radius_s = 8;
                palette.radius_m = 14;
                palette.radius_l = 22;
                palette.bg = Color32::from_rgb(0xF2, 0xEC, 0xE0);
                palette.bg_alt = Color32::from_rgb(0xED, 0xE5, 0xD6);
                palette.sidebar = Color32::from_rgb(0xF1, 0xE9, 0xDA);
                palette.surface = Color32::from_rgb(0xFA, 0xF6, 0xEE);
                palette.surface_hi = Color32::from_rgb(0xF3, 0xEC, 0xDD);
                palette.border = Color32::from_rgb(0xDE, 0xD3, 0xBD);
                palette.border_strong = Color32::from_rgb(0xC9, 0xB9, 0x9A);
                palette.text = Color32::from_rgb(0x4A, 0x3F, 0x33);
                palette.muted = Color32::from_rgb(0x5E, 0x53, 0x45);
                palette.faint = Color32::from_rgb(0x73, 0x66, 0x56);
                palette.accent = Color32::from_rgb(0x28, 0x6E, 0x6A);
                palette.accent_hi = Color32::from_rgb(0x3F, 0x9F, 0x9A);
                palette.accent_lo = Color32::from_rgb(0x1F, 0x5A, 0x57);
                palette.on_accent = Color32::from_rgb(0xFF, 0xFD, 0xF7);
                palette.good = Color32::from_rgb(0x3F, 0x6E, 0x58);
                palette.warn = Color32::from_rgb(0x8A, 0x64, 0x13);
                palette.danger = Color32::from_rgb(0xA8, 0x4A, 0x44);
                palette.accent_soft = with_alpha(palette.accent, 26);
                palette.accent_dim = with_alpha(palette.accent, 12);
            }
            ThemePack::Zzz => {
                palette.dark = true;
                palette.radius_s = 0;
                palette.radius_m = 0;
                palette.radius_l = 0;
                palette.bg = Color32::from_rgb(0x14, 0x14, 0x0F);
                palette.bg_alt = Color32::from_rgb(0x0F, 0x0F, 0x0B);
                palette.sidebar = Color32::from_rgb(0x17, 0x17, 0x0F);
                palette.surface = Color32::from_rgb(0x1E, 0x1E, 0x18);
                palette.surface_hi = Color32::from_rgb(0x26, 0x26, 0x1E);
                palette.border = Color32::from_rgb(0x3A, 0x3A, 0x30);
                palette.border_strong = Color32::from_rgb(0x55, 0x55, 0x4A);
                palette.text = Color32::from_rgb(0xF4, 0xF2, 0xE6);
                palette.muted = Color32::from_rgb(0xA9, 0xA5, 0x8F);
                palette.faint = Color32::from_rgb(0x89, 0x87, 0x77);
                palette.accent = Color32::from_rgb(0xF5, 0xE0, 0x4A);
                palette.accent_hi = Color32::from_rgb(0xFF, 0xF2, 0x7A);
                palette.accent_lo = Color32::from_rgb(0xC9, 0xB7, 0x2E);
                palette.on_accent = Color32::from_rgb(0x14, 0x14, 0x0F);
                palette.good = Color32::from_rgb(0x8F, 0xD6, 0xA0);
                palette.warn = Color32::from_rgb(0xF5, 0xA6, 0x23);
                palette.danger = Color32::from_rgb(0xFF, 0x5A, 0x36);
                palette.accent_soft = with_alpha(palette.accent, 36);
                palette.accent_dim = with_alpha(palette.accent, 18);
            }
            ThemePack::Neon => {
                palette.dark = true;
                palette.radius_s = 12;
                palette.radius_m = 20;
                palette.radius_l = 28;
                palette.bg = Color32::from_rgb(0x14, 0x10, 0x1F);
                palette.bg_alt = Color32::from_rgb(0x0F, 0x0C, 0x18);
                palette.sidebar = Color32::from_rgb(0x16, 0x11, 0x22);
                palette.surface = Color32::from_rgb(0x1E, 0x19, 0x30);
                palette.surface_hi = Color32::from_rgb(0x27, 0x20, 0x40);
                palette.border = Color32::from_rgb(0x3B, 0x35, 0x50);
                palette.border_strong = Color32::from_rgb(0x5A, 0x4F, 0x78);
                palette.text = Color32::from_rgb(0xF0, 0xEE, 0xF8);
                palette.muted = Color32::from_rgb(0x9F, 0x99, 0xB9);
                palette.faint = Color32::from_rgb(0x87, 0x82, 0x9D);
                palette.accent = Color32::from_rgb(0xF4, 0x5B, 0xB6);
                palette.accent_hi = Color32::from_rgb(0xFF, 0x8E, 0xD0);
                palette.accent_lo = Color32::from_rgb(0xC4, 0x3A, 0x8E);
                palette.on_accent = Color32::from_rgb(0x1A, 0x0F, 0x18);
                palette.good = Color32::from_rgb(0x6E, 0xE7, 0xB7);
                palette.warn = Color32::from_rgb(0xFB, 0xBF, 0x24);
                palette.danger = Color32::from_rgb(0xFB, 0x71, 0x85);
                palette.accent_soft = with_alpha(palette.accent, 36);
                palette.accent_dim = with_alpha(palette.accent, 18);
            }
            ThemePack::Soft => {
                palette.dark = false;
                palette.radius_s = 10;
                palette.radius_m = 18;
                palette.radius_l = 26;
                palette.bg = Color32::from_rgb(0xF7, 0xF6, 0xF2);
                palette.bg_alt = Color32::from_rgb(0xF1, 0xF0, 0xEA);
                palette.sidebar = Color32::from_rgb(0xF3, 0xF2, 0xED);
                palette.surface = Color32::from_rgb(0xFD, 0xFC, 0xFA);
                palette.surface_hi = Color32::from_rgb(0xF2, 0xF0, 0xE9);
                palette.border = Color32::from_rgb(0xE6, 0xE3, 0xDC);
                palette.border_strong = Color32::from_rgb(0xD5, 0xD0, 0xC5);
                palette.text = Color32::from_rgb(0x3C, 0x41, 0x49);
                palette.muted = Color32::from_rgb(0x54, 0x5A, 0x63);
                palette.faint = Color32::from_rgb(0x68, 0x6D, 0x75);
                palette.accent = Color32::from_rgb(0x4F, 0x7A, 0x63);
                palette.accent_hi = Color32::from_rgb(0x7F, 0xA8, 0x8F);
                palette.accent_lo = Color32::from_rgb(0x3F, 0x66, 0x50);
                palette.on_accent = Color32::from_rgb(0xFF, 0xFF, 0xFF);
                palette.good = Color32::from_rgb(0x4E, 0x8B, 0x6A);
                palette.warn = Color32::from_rgb(0xA6, 0x7C, 0x2E);
                palette.danger = Color32::from_rgb(0xB2, 0x54, 0x54);
                palette.accent_soft = with_alpha(palette.accent, 30);
                palette.accent_dim = with_alpha(palette.accent, 14);
            }
            ThemePack::Custom => {
                // Custom keeps the Soft shell until the wallpaper palette is
                // wired; the image layer and extracted tint arrive in M3.
                let mut soft = Self::for_pack(ThemePack::Soft, mode, accent, system_dark, daylight);
                soft.pack = ThemePack::Custom;
                soft.density = Density::for_pack(ThemePack::Custom);
                return soft;
            }
        }
        palette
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

/// Pushes a secondary text colour toward the theme ink until it clears
/// `target` against every supplied background. Wallpaper palettes are derived
/// from arbitrary user images, so their muted/faint tokens cannot be fixed
/// constants: this keeps the same visual weight as the named packs while
/// guaranteeing readable normal text.
fn readable_text(color: Color32, ink: Color32, backgrounds: &[Color32], target: f32) -> Color32 {
    let clears = |candidate: Color32| {
        backgrounds
            .iter()
            .all(|background| contrast_ratio(candidate, *background) >= target)
    };
    if clears(color) {
        return color;
    }
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let mid = (low + high) * 0.5;
        if clears(mix(color, ink, mid)) {
            high = mid;
        } else {
            low = mid;
        }
    }
    mix(color, ink, high)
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
    // The derived wallpaper palette has no hand-picked secondary tokens, so
    // clamp them to the same readability floor as the named packs.
    let muted = readable_text(mix(text, bg, 0.42), text, &[bg, surface, surface_hi], 6.0);
    let faint = readable_text(mix(text, bg, 0.62), text, &[bg, surface, surface_hi], 4.5);
    Some(Palette {
        dark: !light,
        pack: ThemePack::Custom,
        density: Density::for_pack(ThemePack::Custom),
        radius_s: 10,
        radius_m: 18,
        radius_l: 26,
        bg,
        bg_alt: mix(bg, Color32::BLACK, 0.18),
        sidebar,
        surface,
        surface_hi,
        border: mix(surface, text, 0.14),
        border_strong: mix(surface, text, 0.26),
        text,
        muted,
        faint,
        accent,
        accent_hi: mix(accent, Color32::WHITE, 0.28),
        accent_lo: mix(accent, Color32::BLACK, 0.20),
        accent_soft: with_alpha(accent, 34),
        accent_dim: with_alpha(accent, 16),
        on_accent: if {
            let l = (0.2126 * accent.r() as f32
                + 0.7152 * accent.g() as f32
                + 0.0722 * accent.b() as f32)
                / 255.0;
            l > 0.55
        } {
            Color32::from_rgb(0x1A, 0x16, 0x12)
        } else {
            Color32::from_rgb(0xFF, 0xFD, 0xF8)
        },
        good: Color32::from_rgb(0x6F, 0xC2, 0x92),
        warn: Color32::from_rgb(0xDD, 0xAE, 0x5A),
        danger: Color32::from_rgb(0xE0, 0x7A, 0x6E),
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
}
