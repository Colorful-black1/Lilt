//! Skin vocabulary for the full-window now-playing page.
//!
//! The library pages and the player intentionally wear different amounts of
//! decoration: the library stays quiet, while the player is allowed to carry
//! the theme's signature (paper and gold for Teyvat, hazard tape for New Eridu,
//! glass and aurora for Neon, a quiet white capsule for Soft). This module
//! keeps those decisions in one place so `now_playing.rs` can concentrate on
//! layout and interaction.

use crate::model::ThemePack;
use crate::spectrum::{spectrum_strand_level, strand_gain, BANDS};
use crate::theme::{mix, with_alpha, CoverPalette, Palette};
use eframe::egui::{
    self, Color32, FontId, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextureHandle,
    Ui, Vec2,
};

#[derive(Clone, Copy, Debug)]
pub struct LyricColors {
    pub active: Color32,
    pub played: Color32,
    pub unplayed: Color32,
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerTheme {
    pub pack: ThemePack,
    pub dark: bool,
    pub hard: bool,
    pub serif: bool,
    pub bg_top: Color32,
    pub bg_bottom: Color32,
    pub halo_a: Color32,
    pub halo_b: Color32,
    pub panel: Color32,
    pub panel_highlight: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub accent_hi: Color32,
    pub accent_lo: Color32,
    pub on_accent: Color32,
    pub spectrum_low: Color32,
    pub spectrum_mid: Color32,
    pub spectrum_high: Color32,
    pub spectrum_glow: Color32,
    pub cover_glow: Color32,
    pub radius_l: f32,
    pub radius_m: f32,
    pub radius_s: f32,
    pub base: Palette,
}

impl PlayerTheme {
    pub fn for_palette(palette: &Palette, cover: &CoverPalette) -> Self {
        let ink = Color32::from_rgb(0xF8, 0xF3, 0xEA);
        match palette.pack {
            ThemePack::Classic => Self {
                pack: palette.pack,
                dark: true,
                hard: false,
                serif: false,
                bg_top: mix(cover.base, Color32::BLACK, 0.58),
                bg_bottom: mix(cover.deep, Color32::BLACK, 0.82),
                halo_a: cover.tint,
                halo_b: cover.glow,
                panel: with_alpha(Color32::WHITE, 10),
                panel_highlight: with_alpha(Color32::WHITE, 42),
                ink,
                muted: with_alpha(ink, 158),
                faint: with_alpha(ink, 96),
                accent: palette.accent,
                accent_hi: palette.accent_hi,
                accent_lo: palette.accent_lo,
                on_accent: palette.on_accent,
                spectrum_low: mix(cover.glow, palette.accent_lo, 0.34),
                spectrum_mid: mix(palette.accent, cover.tint, 0.28),
                spectrum_high: palette.accent_hi,
                spectrum_glow: palette.accent,
                cover_glow: cover.tint,
                radius_l: 26.0,
                radius_m: 20.0,
                radius_s: 12.0,
                base: *palette,
            },
            ThemePack::Genshin => Self {
                pack: palette.pack,
                dark: false,
                hard: false,
                serif: true,
                bg_top: Color32::from_rgb(0xF7, 0xF1, 0xE6),
                bg_bottom: Color32::from_rgb(0xEC, 0xE2, 0xCF),
                halo_a: Color32::from_rgb(0x3F, 0x9F, 0x9A),
                halo_b: Color32::from_rgb(0xC9, 0xA2, 0x4A),
                panel: with_alpha(Color32::from_rgb(0xFB, 0xF7, 0xEF), 238),
                panel_highlight: Color32::from_rgb(0xFF, 0xFD, 0xF8),
                ink: Color32::from_rgb(0x4A, 0x3F, 0x33),
                muted: Color32::from_rgb(0x66, 0x5B, 0x4C),
                faint: Color32::from_rgb(0x8C, 0x7F, 0x6C),
                accent: Color32::from_rgb(0x28, 0x6E, 0x6A),
                accent_hi: Color32::from_rgb(0x3F, 0x9F, 0x9A),
                accent_lo: Color32::from_rgb(0x1F, 0x5A, 0x57),
                on_accent: Color32::from_rgb(0xFF, 0xFD, 0xF7),
                spectrum_low: Color32::from_rgb(0x2C, 0x7C, 0x78),
                spectrum_mid: Color32::from_rgb(0x63, 0xBD, 0xB7),
                spectrum_high: Color32::from_rgb(0xC9, 0xA2, 0x4A),
                spectrum_glow: Color32::from_rgb(0x3F, 0x9F, 0x9A),
                cover_glow: mix(cover.tint, Color32::from_rgb(0x3F, 0x9F, 0x9A), 0.54),
                radius_l: 22.0,
                radius_m: 14.0,
                radius_s: 8.0,
                base: *palette,
            },
            ThemePack::Zzz => Self {
                pack: palette.pack,
                dark: true,
                hard: true,
                serif: false,
                bg_top: Color32::from_rgb(0x17, 0x17, 0x10),
                bg_bottom: Color32::from_rgb(0x0A, 0x0A, 0x07),
                halo_a: Color32::from_rgb(0xF5, 0xE0, 0x4A),
                halo_b: Color32::from_rgb(0xFF, 0x5A, 0x36),
                panel: with_alpha(Color32::from_rgb(0x1E, 0x1E, 0x18), 246),
                panel_highlight: Color32::from_rgb(0x55, 0x55, 0x4A),
                ink: Color32::from_rgb(0xF4, 0xF2, 0xE6),
                muted: Color32::from_rgb(0xA9, 0xA5, 0x8F),
                faint: Color32::from_rgb(0x6E, 0x6B, 0x5B),
                accent: Color32::from_rgb(0xF5, 0xE0, 0x4A),
                accent_hi: Color32::from_rgb(0xFF, 0xF2, 0x7A),
                accent_lo: Color32::from_rgb(0xC9, 0xB7, 0x2E),
                on_accent: Color32::from_rgb(0x14, 0x14, 0x0F),
                spectrum_low: Color32::from_rgb(0xC9, 0xB7, 0x2E),
                spectrum_mid: Color32::from_rgb(0xF5, 0xE0, 0x4A),
                spectrum_high: Color32::from_rgb(0xFF, 0xF2, 0x7A),
                spectrum_glow: Color32::from_rgb(0xF5, 0xE0, 0x4A),
                cover_glow: mix(cover.tint, Color32::from_rgb(0xF5, 0xE0, 0x4A), 0.36),
                radius_l: 0.0,
                radius_m: 0.0,
                radius_s: 0.0,
                base: *palette,
            },
            ThemePack::Neon => Self {
                pack: palette.pack,
                dark: true,
                hard: false,
                serif: false,
                bg_top: Color32::from_rgb(0x1B, 0x10, 0x30),
                bg_bottom: Color32::from_rgb(0x05, 0x03, 0x0C),
                halo_a: Color32::from_rgb(0x9B, 0x5C, 0xFF),
                halo_b: Color32::from_rgb(0xFF, 0x2F, 0x87),
                panel: with_alpha(Color32::from_rgb(0x1E, 0x19, 0x30), 176),
                panel_highlight: with_alpha(Color32::WHITE, 48),
                ink: Color32::from_rgb(0xF7, 0xF4, 0xFF),
                muted: Color32::from_rgba_unmultiplied(0xF7, 0xF4, 0xFF, 150),
                faint: Color32::from_rgba_unmultiplied(0xF7, 0xF4, 0xFF, 88),
                accent: Color32::from_rgb(0xF4, 0x5B, 0xB6),
                accent_hi: Color32::from_rgb(0xFF, 0x8E, 0xD0),
                accent_lo: Color32::from_rgb(0xC4, 0x3A, 0x8E),
                on_accent: Color32::from_rgb(0x1A, 0x0F, 0x18),
                spectrum_low: Color32::from_rgb(0x3E, 0xE8, 0xFF),
                spectrum_mid: Color32::from_rgb(0x9B, 0x5C, 0xFF),
                spectrum_high: Color32::from_rgb(0xFF, 0x2F, 0x87),
                spectrum_glow: Color32::from_rgb(0xFF, 0x2F, 0x87),
                cover_glow: mix(cover.tint, Color32::from_rgb(0xFF, 0x2F, 0x87), 0.42),
                radius_l: 28.0,
                radius_m: 20.0,
                radius_s: 12.0,
                base: *palette,
            },
            ThemePack::Soft => Self {
                pack: palette.pack,
                dark: false,
                hard: false,
                serif: false,
                bg_top: Color32::from_rgb(0xFB, 0xFA, 0xF7),
                bg_bottom: Color32::from_rgb(0xF0, 0xEF, 0xE8),
                halo_a: Color32::from_rgb(0xD7, 0xE5, 0xDB),
                halo_b: Color32::from_rgb(0xF4, 0xE4, 0xD4),
                panel: with_alpha(Color32::WHITE, 236),
                panel_highlight: Color32::WHITE,
                ink: Color32::from_rgb(0x3C, 0x41, 0x49),
                muted: Color32::from_rgb(0x6B, 0x71, 0x7B),
                faint: Color32::from_rgb(0x9A, 0xA0, 0xA8),
                accent: Color32::from_rgb(0x4F, 0x7A, 0x63),
                accent_hi: Color32::from_rgb(0x7F, 0xA8, 0x8F),
                accent_lo: Color32::from_rgb(0x3F, 0x66, 0x50),
                on_accent: Color32::WHITE,
                spectrum_low: Color32::from_rgb(0x8F, 0xB3, 0x9A),
                spectrum_mid: Color32::from_rgb(0x5E, 0x8A, 0x70),
                spectrum_high: Color32::from_rgb(0x3F, 0x66, 0x50),
                spectrum_glow: Color32::from_rgb(0x7F, 0xA8, 0x8F),
                cover_glow: mix(cover.tint, Color32::from_rgb(0x7F, 0xA8, 0x8F), 0.48),
                radius_l: 26.0,
                radius_m: 18.0,
                radius_s: 10.0,
                base: *palette,
            },
            ThemePack::Custom => Self {
                pack: palette.pack,
                dark: palette.dark,
                hard: false,
                serif: false,
                bg_top: palette.bg,
                bg_bottom: palette.bg_alt,
                halo_a: palette.accent,
                halo_b: mix(palette.accent, Color32::WHITE, 0.32),
                panel: with_alpha(palette.surface, if palette.dark { 196 } else { 232 }),
                panel_highlight: with_alpha(Color32::WHITE, 38),
                ink: palette.text,
                muted: palette.muted,
                faint: palette.faint,
                accent: palette.accent,
                accent_hi: palette.accent_hi,
                accent_lo: palette.accent_lo,
                on_accent: palette.on_accent,
                spectrum_low: mix(palette.accent, palette.bg, 0.34),
                spectrum_mid: palette.accent,
                spectrum_high: palette.accent_hi,
                spectrum_glow: palette.accent,
                cover_glow: mix(cover.tint, palette.accent, 0.38),
                radius_l: 26.0,
                radius_m: 18.0,
                radius_s: 10.0,
                base: *palette,
            },
        }
    }

    pub fn display_font(&self, size: f32) -> FontId {
        if self.serif {
            crate::theme::serif_font(size)
        } else {
            crate::theme::display_font(size)
        }
    }

    /// Colours for the lyric sheet on the full-player page.
    ///
    /// These intentionally follow the active pack rather than the desktop
    /// lyric colour overrides: those overrides belong to the always-on-top
    /// overlay, which can sit on any wallpaper. Reusing the warm-white desktop
    /// default here made unplayed lines disappear on the light Genshin and
    /// Soft backdrops.
    pub fn lyric_colors(&self, opacity: f32) -> LyricColors {
        let opacity = opacity.clamp(0.0, 1.0);
        let alpha = |value: u8| ((value as f32 * opacity).round() as u8).clamp(0, 255);
        let active = if self.dark {
            self.accent_hi
        } else {
            self.accent
        };
        LyricColors {
            active: with_alpha(active, alpha(255)),
            // `muted`/`faint` can already carry alpha (Classic), so derive the
            // hierarchy from the opaque ink instead of re-alphaing those.
            played: with_alpha(self.ink, alpha(if self.dark { 130 } else { 150 })),
            unplayed: with_alpha(self.ink, alpha(255)),
        }
    }

    pub fn widget_palette(&self) -> Palette {
        let mut palette = self.base;
        palette.dark = self.dark;
        palette.bg = self.panel;
        palette.surface = if self.dark {
            with_alpha(Color32::WHITE, 12)
        } else {
            mix(self.panel, self.ink, 0.035)
        };
        palette.surface_hi = if self.dark {
            with_alpha(Color32::WHITE, 20)
        } else {
            mix(self.panel, self.ink, 0.075)
        };
        palette.border = with_alpha(self.ink, if self.dark { 28 } else { 24 });
        palette.border_strong = with_alpha(self.ink, if self.dark { 46 } else { 38 });
        palette.text = self.ink;
        palette.muted = self.muted;
        palette.faint = self.faint;
        palette.accent = self.accent;
        palette.accent_hi = self.accent_hi;
        palette.accent_lo = self.accent_lo;
        palette.on_accent = self.on_accent;
        palette.accent_soft = with_alpha(self.accent, 32);
        palette.accent_dim = with_alpha(self.accent, 16);
        palette
    }

    /// Wallpaper textures belong to the Custom pack alone. Keeping this check
    /// on the skin prevents a previously uploaded wallpaper from leaking into
    /// the player after switching to another theme.
    pub fn uses_custom_wallpaper(&self) -> bool {
        self.pack == ThemePack::Custom
    }

    /// Paint the full-window backdrop. `energy` is the smoothed low-band level
    /// and `custom_texture` is honoured only by the Custom wallpaper pack.
    pub fn paint_backdrop(
        &self,
        ui: &Ui,
        rect: Rect,
        now: f32,
        playing: bool,
        energy: f32,
        custom_texture: Option<&TextureHandle>,
    ) {
        let painter = ui.painter().with_clip_rect(rect);
        if self.uses_custom_wallpaper() {
            if let Some(texture) = custom_texture {
                painter.image(
                    texture.id(),
                    rect,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
                painter.rect_filled(rect, 0.0, with_alpha(self.bg_bottom, 132));
            } else {
                vertical_gradient(&painter, rect, self.bg_top, self.bg_bottom);
            }
        } else {
            vertical_gradient(&painter, rect, self.bg_top, self.bg_bottom);
        }

        let drift = (now * 0.018).sin() * 0.045;
        let pulse = if playing {
            0.5 + 0.5 * (now * 0.42).sin()
        } else {
            0.0
        };
        let short = rect.width().min(rect.height());
        match self.pack {
            ThemePack::Classic => {
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.right() - rect.width() * (0.10 + drift),
                        rect.top() + rect.height() * (0.08 + drift * 0.55),
                    ),
                    short * (0.34 + pulse * 0.02 + energy * 0.035),
                    self.halo_a,
                    (28.0 + pulse * 7.0 + energy * 30.0) as u8,
                );
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.left() + rect.width() * (0.04 + drift * 0.4),
                        rect.bottom() - rect.height() * 0.04,
                    ),
                    short * (0.28 + energy * 0.03),
                    self.halo_b,
                    (24.0 + pulse * 5.0 + energy * 26.0) as u8,
                );
            }
            ThemePack::Genshin => {
                // Two warm washes and a few long, thin wind arcs keep the
                // parchment from reading as flat cream without becoming a
                // dark immersive backdrop.
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.left() + rect.width() * 0.12,
                        rect.top() + rect.height() * 0.08,
                    ),
                    short * 0.62,
                    self.halo_a,
                    14,
                );
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.right() - rect.width() * 0.04,
                        rect.bottom() - rect.height() * 0.10,
                    ),
                    short * 0.58,
                    self.halo_b,
                    18,
                );
                for index in 0..3 {
                    let radius = short * (0.38 + index as f32 * 0.10);
                    painter.circle_stroke(
                        Pos2::new(
                            rect.left() + rect.width() * (0.08 - drift * 0.3),
                            rect.top() + rect.height() * (0.22 + index as f32 * 0.12),
                        ),
                        radius,
                        Stroke::new(1.0, with_alpha(self.accent, 12 - index as u8 * 3)),
                    );
                }
                gold_corners(&painter, rect.shrink(14.0), self.accent, 22.0, 120);
            }
            ThemePack::Zzz => {
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.right() - rect.width() * 0.06,
                        rect.top() + rect.height() * 0.02,
                    ),
                    short * 0.52,
                    self.halo_a,
                    22,
                );
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.left() + rect.width() * 0.10,
                        rect.bottom() - rect.height() * 0.06,
                    ),
                    short * 0.44,
                    self.halo_b,
                    12,
                );
                // Low-contrast scanlines.
                let mut y = rect.top();
                while y < rect.bottom() {
                    painter.line_segment(
                        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                        Stroke::new(1.0, with_alpha(Color32::WHITE, 5)),
                    );
                    y += 12.0;
                }
                hazard_strip(
                    &painter,
                    Rect::from_min_max(rect.left_top(), Pos2::new(rect.right(), rect.top() + 7.0)),
                    self.accent,
                    self.on_accent,
                );
            }
            ThemePack::Neon => {
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.right() - rect.width() * (0.10 + drift),
                        rect.top() + rect.height() * (0.08 + drift * 0.55),
                    ),
                    short * (0.36 + pulse * 0.02 + energy * 0.035),
                    self.halo_b,
                    (30.0 + pulse * 6.0 + energy * 36.0) as u8,
                );
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.left() + rect.width() * (0.02 + drift * 0.4),
                        rect.bottom() - rect.height() * 0.02,
                    ),
                    short * (0.32 + energy * 0.03),
                    self.halo_a,
                    (26.0 + pulse * 5.0 + energy * 28.0) as u8,
                );
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.left() + rect.width() * 0.72,
                        rect.bottom() + rect.height() * 0.15,
                    ),
                    short * 0.40,
                    Color32::from_rgb(0x22, 0xD3, 0xEE),
                    14,
                );
                // Star field: deterministic points, no per-frame allocation.
                let mut seed = 0x9E37_79B9u32;
                for _ in 0..18 {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let x = rect.left() + (seed as f32 / u32::MAX as f32) * rect.width();
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let y = rect.top() + (seed as f32 / u32::MAX as f32) * rect.height();
                    painter.circle_filled(
                        Pos2::new(x, y),
                        0.7,
                        with_alpha(Color32::WHITE, 22 + (seed % 30) as u8),
                    );
                }
                let step = 144.0;
                let mut x = rect.left();
                while x < rect.right() {
                    painter.line_segment(
                        [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                        Stroke::new(1.0, with_alpha(Color32::WHITE, 7)),
                    );
                    x += step;
                }
                let mut y = rect.top();
                while y < rect.bottom() {
                    painter.line_segment(
                        [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
                        Stroke::new(1.0, with_alpha(Color32::WHITE, 6)),
                    );
                    y += step;
                }
            }
            ThemePack::Soft => {
                // Soft intentionally has no ornament; the paper gradient and
                // card shadows carry the hierarchy.
            }
            ThemePack::Custom => {
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.right() - rect.width() * 0.10,
                        rect.top() + rect.height() * 0.08,
                    ),
                    short * 0.58,
                    self.halo_a,
                    30,
                );
                soft_orb(
                    &painter,
                    Pos2::new(
                        rect.left() + rect.width() * 0.08,
                        rect.bottom() - rect.height() * 0.08,
                    ),
                    short * 0.54,
                    self.halo_b,
                    24,
                );
            }
        }

        // Gentle top and bottom vignette. On light packs it is a paper shade,
        // on dark packs it deepens the edges so panels/highlights float.
        let shade = if self.dark {
            Color32::BLACK
        } else {
            mix(self.bg_bottom, Color32::BLACK, 0.18)
        };
        vertical_gradient_alpha(
            &painter,
            Rect::from_min_max(
                rect.left_top(),
                Pos2::new(rect.right(), rect.top() + rect.height() * 0.22),
            ),
            with_alpha(shade, if self.dark { 100 } else { 20 }),
            Color32::TRANSPARENT,
        );
        vertical_gradient_alpha(
            &painter,
            Rect::from_min_max(
                Pos2::new(rect.left(), rect.bottom() - rect.height() * 0.26),
                rect.right_bottom(),
            ),
            Color32::TRANSPARENT,
            with_alpha(shade, if self.dark { 120 } else { 14 }),
        );
    }

    /// Draw the album cover's theme-specific aura. Returns the rect the cover
    /// image should occupy; the aura deliberately extends outside it.
    pub fn paint_cover_aura(
        &self,
        painter: &Painter,
        rect: Rect,
        energy: f32,
        breath: f32,
        time: f32,
    ) -> Rect {
        let display = Rect::from_center_size(rect.center(), rect.size() * breath);
        match self.pack {
            ThemePack::Genshin => {
                painter.rect_filled(
                    display.expand(10.0 + 14.0 * energy),
                    egui::CornerRadius::same(26),
                    with_alpha(self.cover_glow, (10.0 + 36.0 * energy) as u8),
                );
                for spread in [7.0, 4.0] {
                    painter.rect_stroke(
                        display.expand(spread),
                        egui::CornerRadius::same((self.radius_l + spread) as u8),
                        Stroke::new(
                            1.0,
                            with_alpha(self.spectrum_high, if spread > 5.0 { 50 } else { 110 }),
                        ),
                        StrokeKind::Inside,
                    );
                }
            }
            ThemePack::Zzz => {
                painter.rect_filled(
                    display.translate(Vec2::new(6.0, 6.0)),
                    0.0,
                    with_alpha(Color32::BLACK, 210),
                );
                painter.rect_filled(
                    display.expand(6.0 + 6.0 * energy),
                    0.0,
                    with_alpha(self.accent, (14.0 + 34.0 * energy) as u8),
                );
            }
            ThemePack::Neon => {
                let spin = if crate::ui::motion::reduce_motion() {
                    0.0
                } else {
                    time * 0.35
                };
                for layer in 0..3 {
                    let tint = if layer == 0 {
                        self.halo_b
                    } else if layer == 1 {
                        self.halo_a
                    } else {
                        Color32::from_rgb(0x22, 0xD3, 0xEE)
                    };
                    let expand = 8.0 + layer as f32 * 7.0 + energy * 14.0;
                    painter.rect_filled(
                        display.expand(expand),
                        egui::CornerRadius::same((self.radius_l + expand) as u8),
                        with_alpha(
                            tint,
                            ((26.0 - layer as f32 * 5.0) * (0.55 + energy * 0.65)
                                + spin.sin().abs() * 4.0) as u8,
                        ),
                    );
                }
            }
            ThemePack::Soft => {
                painter.rect_filled(
                    display.translate(Vec2::new(0.0, 10.0)).expand(4.0),
                    egui::CornerRadius::same((self.radius_l + 8.0) as u8),
                    with_alpha(Color32::from_rgb(0x3C, 0x41, 0x49), 18),
                );
                painter.rect_filled(
                    display.expand(14.0 + 12.0 * energy),
                    egui::CornerRadius::same((self.radius_l + 16.0) as u8),
                    with_alpha(self.cover_glow, (10.0 + 26.0 * energy) as u8),
                );
            }
            _ => {
                let halo = display.expand(10.0 + 18.0 * energy);
                painter.rect_filled(
                    halo,
                    egui::CornerRadius::same((self.radius_l - 2.0) as u8),
                    with_alpha(self.cover_glow, (14.0 + 52.0 * energy) as u8),
                );
                painter.rect_filled(
                    display.expand(8.0),
                    egui::CornerRadius::same((self.radius_l - 6.0) as u8),
                    with_alpha(Color32::BLACK, 110),
                );
                painter.rect_filled(
                    display.expand(3.0),
                    egui::CornerRadius::same((self.radius_l - 9.0) as u8),
                    with_alpha(self.accent, 18),
                );
            }
        }
        display
    }
}

pub fn paint_gradient_text(
    painter: &Painter,
    pos: Pos2,
    text: &str,
    font: FontId,
    colors: [Color32; 3],
) -> Vec2 {
    // PLACEHOLDER lets each clipped copy take its own gradient colour; a
    // concrete colour here would freeze the whole title white.
    let galley = painter.layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    let width = galley.size().x;
    let steps = 5;
    for index in 0..steps {
        let t0 = index as f32 / steps as f32;
        let t1 = (index + 1) as f32 / steps as f32;
        let color = spectrum_color(colors, t0);
        let clip = Rect::from_min_max(
            Pos2::new(pos.x + width * t0 - 0.5, pos.y - 3.0),
            Pos2::new(pos.x + width * t1 + 0.5, pos.y + galley.size().y + 3.0),
        );
        painter
            .with_clip_rect(clip)
            .galley(pos, galley.clone(), color);
    }
    galley.size()
}

pub fn spectrum_color(colors: [Color32; 3], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        mix(colors[0], colors[1], t * 2.0)
    } else {
        mix(colors[1], colors[2], (t - 0.5) * 2.0)
    }
}

pub fn vertical_gradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    vertical_gradient_alpha(painter, rect, top, bottom);
}

/// Left-to-right colour ramp. The caption bar uses it to darken only the
/// window-button cluster when a photo shows through the bar.
pub fn horizontal_gradient(painter: &Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.left_top(),
        uv: egui::epaint::WHITE_UV,
        color: left,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.left_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: left,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.right_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: right,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.right_top(),
        uv: egui::epaint::WHITE_UV,
        color: right,
    });
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn vertical_gradient_alpha(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.left_top(),
        uv: egui::epaint::WHITE_UV,
        color: top,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.right_top(),
        uv: egui::epaint::WHITE_UV,
        color: top,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.right_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: bottom,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.left_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: bottom,
    });
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn soft_orb(painter: &Painter, center: Pos2, radius: f32, color: Color32, alpha: u8) {
    if alpha == 0 {
        return;
    }
    // egui has no blur brush, so three deliberately offset translucent discs
    // stand in for a radial falloff. The largest one is cheap and static.
    painter.circle_filled(center, radius, with_alpha(color, alpha / 9));
    painter.circle_filled(center, radius * 0.72, with_alpha(color, alpha / 6));
    painter.circle_filled(center, radius * 0.46, with_alpha(color, alpha / 2));
}

fn gold_corners(painter: &Painter, rect: Rect, color: Color32, length: f32, alpha: u8) {
    let stroke = Stroke::new(1.0, with_alpha(color, alpha));
    for (corner, dx, dy) in [
        (rect.left_top(), 1.0, 1.0),
        (rect.right_top(), -1.0, 1.0),
        (rect.left_bottom(), 1.0, -1.0),
        (rect.right_bottom(), -1.0, -1.0),
    ] {
        painter.line_segment([corner, corner + Vec2::new(dx * length, 0.0)], stroke);
        painter.line_segment([corner, corner + Vec2::new(0.0, dy * length)], stroke);
    }
}

fn hazard_strip(painter: &Painter, rect: Rect, accent: Color32, ink: Color32) {
    painter.rect_filled(rect, 0.0, accent);
    let clip = painter.with_clip_rect(rect);
    let mut x = rect.left() - rect.height();
    while x < rect.right() + rect.height() {
        let points = vec![
            Pos2::new(x, rect.bottom()),
            Pos2::new(x + rect.height() * 0.72, rect.top()),
            Pos2::new(x + rect.height() * 1.42, rect.top()),
            Pos2::new(x + rect.height() * 0.70, rect.bottom()),
        ];
        clip.add(egui::Shape::convex_polygon(points, ink, Stroke::NONE));
        x += rect.height() * 1.72;
    }
}

/// The player's fine filament spectrum. Real FFT bands are sampled into thin,
/// centre-mirrored light threads with fixed per-thread gain texture and small
/// peak sparks, rather than wide chart bars. Only two meshes are submitted per
/// frame, so increasing visual density does not add per-strand draw calls.
pub fn player_spectrum(
    ui: &mut Ui,
    values: &[f32; BANDS],
    theme: &PlayerTheme,
    playing: bool,
    height: f32,
) -> Response {
    let width = ui.available_width().max(80.0);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, height.max(42.0)), Sense::hover());
    let painter = ui.painter().with_clip_rect(rect);
    let inner = rect.shrink2(Vec2::new(4.0, 5.0));
    if inner.width() < 24.0 || inner.height() < 16.0 {
        return response;
    }

    let count = ((inner.width() / 4.8) as usize).clamp(56, 120);
    let levels_id = ui
        .scope_id()
        .with(("player_spectrum_levels", theme.pack as u8));
    let peaks_id = ui
        .scope_id()
        .with(("player_spectrum_peaks", theme.pack as u8));
    let mut levels: Vec<f32> = ui
        .data(|data| data.get_temp(levels_id))
        .unwrap_or_else(|| vec![0.0; count]);
    let mut peaks: Vec<f32> = ui
        .data(|data| data.get_temp(peaks_id))
        .unwrap_or_else(|| vec![0.0; count]);
    if levels.len() != count {
        levels = vec![0.0; count];
    }
    if peaks.len() != count {
        peaks = vec![0.0; count];
    }
    let dt = ui.ctx().input(|input| input.stable_dt).clamp(0.0, 0.05);
    let reduce_motion = crate::ui::motion::reduce_motion();

    for index in 0..count {
        let position = if count > 1 {
            index as f32 * (BANDS - 1) as f32 / (count - 1) as f32
        } else {
            0.0
        };
        let target = (spectrum_strand_level(values, position) * strand_gain(index))
            .powf(0.78)
            .clamp(0.0, 1.0);
        let rate = if target > levels[index] { 18.0 } else { 9.0 };
        levels[index] += (target - levels[index]) * (dt * rate).clamp(0.0, 1.0);
        if levels[index] >= peaks[index] {
            peaks[index] = levels[index];
        } else if playing && !reduce_motion {
            peaks[index] = (peaks[index] - dt * 0.55).max(levels[index]);
        } else {
            peaks[index] = levels[index];
        }
    }
    ui.data_mut(|data| {
        data.insert_temp(levels_id, levels.clone());
        data.insert_temp(peaks_id, peaks.clone());
    });

    let mid_y = (inner.top() + inner.bottom()) * 0.5;
    let axis_alpha = if theme.dark { 24 } else { 26 };
    painter.line_segment(
        [
            Pos2::new(inner.left(), mid_y),
            Pos2::new(inner.right(), mid_y),
        ],
        Stroke::new(1.0, with_alpha(theme.ink, axis_alpha)),
    );

    let any_signal = values.iter().any(|value| *value > 0.015);
    if !any_signal {
        let mut x = inner.left() + 3.0;
        while x < inner.right() {
            painter.line_segment(
                [Pos2::new(x, mid_y - 1.0), Pos2::new(x, mid_y + 1.0)],
                Stroke::new(1.1, with_alpha(theme.spectrum_mid, 34)),
            );
            x += 7.0;
        }
        return response;
    }

    let slot = inner.width() / count as f32;
    let strand_w = (slot * 0.32).clamp(1.1, 1.9);
    let half_max = (inner.height() * 0.5 - 2.0).max(5.0);
    let palette = [theme.spectrum_low, theme.spectrum_mid, theme.spectrum_high];
    let mut glow_mesh = egui::Mesh::default();
    let mut core_mesh = egui::Mesh::default();

    for index in 0..count {
        let t = if count > 1 {
            index as f32 / (count - 1) as f32
        } else {
            0.0
        };
        let base_col = spectrum_color(palette, t);
        let level = levels[index].clamp(0.0, 1.0);
        let half_h = (1.1 + half_max * level).min(half_max);
        let cx = inner.left() + (index as f32 + 0.5) * slot;
        let core_alpha = ((if theme.dark { 168.0 } else { 176.0 }) + 68.0 * level).round() as u8;
        let tip_col = with_alpha(base_col, core_alpha.saturating_sub(24));
        let axis_col = with_alpha(
            mix(
                base_col,
                if theme.dark {
                    theme.spectrum_high
                } else {
                    theme.spectrum_low
                },
                0.35,
            ),
            core_alpha,
        );

        if theme.pack != ThemePack::Soft {
            let gx0 = cx - strand_w * 1.25;
            let gx1 = cx + strand_w * 1.25;
            let glow_tip = with_alpha(theme.spectrum_glow, 14);
            let glow_axis = with_alpha(theme.spectrum_glow, 28);
            push_quad(
                &mut glow_mesh,
                Rect::from_min_max(Pos2::new(gx0, mid_y - half_h), Pos2::new(gx1, mid_y)),
                glow_tip,
                glow_axis,
            );
            push_quad(
                &mut glow_mesh,
                Rect::from_min_max(Pos2::new(gx0, mid_y), Pos2::new(gx1, mid_y + half_h)),
                glow_axis,
                glow_tip,
            );
        }

        let x0 = cx - strand_w * 0.5;
        let x1 = cx + strand_w * 0.5;
        push_quad(
            &mut core_mesh,
            Rect::from_min_max(Pos2::new(x0, mid_y - half_h), Pos2::new(x1, mid_y)),
            tip_col,
            axis_col,
        );
        push_quad(
            &mut core_mesh,
            Rect::from_min_max(Pos2::new(x0, mid_y), Pos2::new(x1, mid_y + half_h)),
            axis_col,
            tip_col,
        );

        if peaks[index] > level + 0.025 && peaks[index] > 0.08 {
            let peak_half = (1.1 + half_max * peaks[index].clamp(0.0, 1.0)).min(half_max);
            let dot_color = with_alpha(theme.spectrum_high, (145.0 + 85.0 * level) as u8);
            let dot_size = Vec2::new(strand_w.max(1.1), 1.2);
            push_quad(
                &mut core_mesh,
                Rect::from_center_size(Pos2::new(cx, mid_y - peak_half - 1.0), dot_size),
                dot_color,
                dot_color,
            );
            push_quad(
                &mut core_mesh,
                Rect::from_center_size(Pos2::new(cx, mid_y + peak_half + 1.0), dot_size),
                dot_color,
                dot_color,
            );
        }
    }

    if !glow_mesh.is_empty() {
        painter.add(egui::Shape::mesh(glow_mesh));
    }
    if !core_mesh.is_empty() {
        painter.add(egui::Shape::mesh(core_mesh));
    }
    response
}

fn push_quad(mesh: &mut egui::Mesh, rect: Rect, top: Color32, bottom: Color32) {
    if rect.height() <= 0.1 || rect.width() <= 0.1 {
        return;
    }
    let base = mesh.vertices.len() as u32;
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.left_top(),
        uv: egui::epaint::WHITE_UV,
        color: top,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.right_top(),
        uv: egui::epaint::WHITE_UV,
        color: top,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.right_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: bottom,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rect.left_bottom(),
        uv: egui::epaint::WHITE_UV,
        color: bottom,
    });
    mesh.indices
        .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Accent, ThemeMode};

    fn theme_for(pack: ThemePack) -> PlayerTheme {
        let palette = Palette::for_pack(pack, ThemeMode::Light, Accent::Sage, false, true);
        let cover = CoverPalette {
            base: Color32::from_rgb(0x18, 0x24, 0x20),
            deep: Color32::from_rgb(0x0B, 0x10, 0x0E),
            tint: palette.accent,
            glow: palette.accent_hi,
            ink: palette.text,
            stripe: palette.accent,
        };
        PlayerTheme::for_palette(&palette, &cover)
    }

    #[test]
    fn light_packs_keep_unplayed_lyrics_dark() {
        // R1 fixes the Custom fallback pack to dark glass (wallpaper polarity
        // only applies once a real wallpaper palette is loaded).
        for pack in [ThemePack::Genshin, ThemePack::Soft] {
            let theme = theme_for(pack);
            assert!(!theme.dark, "{pack:?} should use the light player skin");
            let colors = theme.lyric_colors(1.0);
            assert!(
                colors.unplayed.r() < 0x80
                    && colors.unplayed.g() < 0x80
                    && colors.unplayed.b() < 0x80,
                "{pack:?} unplayed lyrics are too light: {:?}",
                colors.unplayed
            );
            assert_eq!(colors.unplayed.a(), 255);
            assert!(colors.played.a() < colors.unplayed.a());
        }
    }

    #[test]
    fn custom_player_skin_follows_palette_polarity() {
        // No wallpaper chosen: R1 Custom fallback is dark glass.
        let fallback = theme_for(ThemePack::Custom);
        assert!(fallback.dark, "Custom fallback should use dark glass skin");
        assert!(fallback.lyric_colors(1.0).unplayed.r() >= 0x80);

        // Light wallpaper loaded: wallpaper palette polarity drives the player.
        let light_pixels = [248u8, 245, 238, 255].repeat(64);
        let mut palette = crate::theme::palette_from_wallpaper(&light_pixels)
            .expect("light wallpaper palette");
        palette.pack = ThemePack::Custom;
        let cover = CoverPalette {
            base: Color32::from_rgb(0xEE, 0xE8, 0xDC),
            deep: Color32::from_rgb(0xDD, 0xD4, 0xC4),
            tint: palette.accent,
            glow: palette.accent_hi,
            ink: palette.text,
            stripe: palette.accent,
        };
        let light_theme = PlayerTheme::for_palette(&palette, &cover);
        assert!(!light_theme.dark, "light wallpaper should keep light skin");
        assert!(light_theme.lyric_colors(1.0).unplayed.r() < 0x80);
    }

    #[test]
    fn lyric_opacity_scales_alpha() {
        let theme = theme_for(ThemePack::Genshin);
        let full = theme.lyric_colors(1.0);
        let dim = theme.lyric_colors(0.5);
        assert!(dim.unplayed.a() < full.unplayed.a());
        assert!(dim.played.a() < full.played.a());
    }

    #[test]
    fn player_spectrum_batches_fine_filaments_into_bounded_meshes() {
        let ctx = egui::Context::default();
        let theme = theme_for(ThemePack::Neon);
        let values = std::array::from_fn(|i| if i % 4 == 0 { 0.85 } else { 0.35 });
        let mut last_shapes = Vec::new();
        for _ in 0..12 {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| {
                        ui.set_width(420.0);
                        player_spectrum(ui, &values, &theme, true, 60.0);
                    });
            });
            output.textures_delta.clear();
            last_shapes = output.shapes;
        }
        let meshes: Vec<&egui::Mesh> = last_shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Mesh(mesh) => Some(mesh.as_ref()),
                _ => None,
            })
            .collect();
        assert_eq!(
            meshes.len(),
            2,
            "glow and core should batch into two meshes"
        );
        for mesh in meshes {
            assert!(!mesh.vertices.is_empty());
            assert!(mesh.vertices.len() > 500, "expected dense filaments");
            assert!(
                mesh.indices
                    .iter()
                    .all(|index| (*index as usize) < mesh.vertices.len()),
                "mesh indices must reference valid vertices",
            );
        }
    }

    #[test]
    fn only_custom_pack_accepts_wallpaper() {
        for pack in ThemePack::ALL {
            assert_eq!(
                theme_for(pack).uses_custom_wallpaper(),
                pack == ThemePack::Custom,
                "{pack:?} wallpaper policy regressed"
            );
        }
    }
}
