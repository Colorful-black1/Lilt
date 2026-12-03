//! Skin-level decoration painted behind page content.
//!
//! Colours, radii and spacing live in `Palette` / `Density`; this module adds
//! the few non-colour signatures a pack needs without touching the page layout:
//! the Genshin gold corners, the ZZZ hazard strip, the Neon aurora wash and the
//! Custom wallpaper layer. Everything is painted once per frame before the page
//! and is clipped to the central panel.
//!
//! The Custom wallpaper is special: it is not a page decoration but the window
//! surface itself. It is painted once across the whole client area in the
//! background layer, and every panel then washes over it, so the caption bar,
//! navigation column, player bar and page all share one continuous picture
//! instead of the page reading as a framed card inside a dark window.

use crate::model::ThemePack;
use crate::theme::{mix, with_alpha, Palette};
use eframe::egui::{self, Color32, Rect, Shape, Stroke, Ui};

/// Wash over the image where page content (rows, lyrics, tables) needs the
/// most contrast.
pub const WALLPAPER_CONTENT_WASH: u8 = 196;
/// Wash over the chrome: caption bar, top bar, navigation column, player bar.
/// Mostly empty space, so the picture is allowed to show through.
pub const WALLPAPER_CHROME_WASH_DARK: u8 = 150;
/// Light wallpapers keep a heavier wash because their palette uses dark ink.
pub const WALLPAPER_CHROME_WASH_LIGHT: u8 = 202;

/// Paints the Custom wallpaper once across the whole client area, underneath
/// every panel. Returns whether a wallpaper is now behind the window chrome, so
/// callers know their surfaces have to be washed instead of filled.
pub fn paint_window(
    ctx: &egui::Context,
    palette: &Palette,
    wallpaper: Option<&egui::TextureHandle>,
) -> bool {
    if palette.pack != ThemePack::Custom {
        return false;
    }
    let Some(texture) = wallpaper else {
        return false;
    };
    let rect = ctx.content_rect();
    ctx.layer_painter(egui::LayerId::background()).image(
        texture.id(),
        rect,
        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    true
}

/// The wash the caption bar uses over the window wallpaper.
pub fn chrome_wash(dark: bool) -> u8 {
    if dark {
        WALLPAPER_CHROME_WASH_DARK
    } else {
        WALLPAPER_CHROME_WASH_LIGHT
    }
}

/// Page content fill. Translucent over a wallpaper so the image continues
/// behind the panel's padding instead of drawing a dark frame around the page.
pub fn content_fill(palette: &Palette, wallpaper: bool) -> Color32 {
    if wallpaper {
        with_alpha(palette.bg, WALLPAPER_CONTENT_WASH)
    } else {
        palette.bg
    }
}

/// Chrome fill (top bar, navigation column, player bar). Translucent over a
/// wallpaper so the whole window reads as one surface.
pub fn chrome_fill(palette: &Palette, wallpaper: bool, base: Color32) -> Color32 {
    if wallpaper {
        with_alpha(base, chrome_wash(palette.dark))
    } else {
        base
    }
}

pub fn paint_content(ui: &Ui, palette: &Palette) {
    let rect = ui.max_rect();
    match palette.pack {
        ThemePack::Classic => {}
        ThemePack::Genshin => genshin(ui, palette, rect),
        ThemePack::Zzz => zzz(ui, palette, rect),
        ThemePack::Neon => neon(ui, palette, rect),
        ThemePack::Soft => {}
        // The wallpaper is painted for the whole window in `paint_window`; the
        // panel wash above it supplies the page contrast.
        ThemePack::Custom => {}
    }
}

fn genshin(ui: &Ui, palette: &Palette, rect: Rect) {
    let painter = ui.painter();
    // A barely-there warm wash keeps the parchment from reading as flat cream.
    painter.rect_filled(
        rect,
        0.0,
        with_alpha(mix(palette.bg, palette.accent_hi, 0.04), 255),
    );
    let len = 24.0;
    let stroke = Stroke::new(1.0, with_alpha(palette.border_strong, 190));
    for (corner, dx, dy) in [
        (rect.left_top(), 1.0, 1.0),
        (rect.right_top(), -1.0, 1.0),
        (rect.left_bottom(), 1.0, -1.0),
        (rect.right_bottom(), -1.0, -1.0),
    ] {
        painter.line_segment([corner, corner + egui::vec2(dx * len, 0.0)], stroke);
        painter.line_segment([corner, corner + egui::vec2(0.0, dy * len)], stroke);
    }
}

fn zzz(ui: &Ui, palette: &Palette, rect: Rect) {
    let painter = ui.painter();
    let band = Rect::from_min_max(rect.left_top(), egui::pos2(rect.right(), rect.top() + 6.0));
    painter.rect_filled(band, 0.0, palette.surface_hi);
    let step = 18.0;
    let mut x = rect.left() - 8.0;
    while x < rect.right() {
        let points = vec![
            egui::pos2(x, band.top()),
            egui::pos2(x + 8.0, band.top()),
            egui::pos2(x + 14.0, band.bottom()),
            egui::pos2(x + 6.0, band.bottom()),
        ];
        painter.add(Shape::convex_polygon(points, palette.accent, Stroke::NONE));
        x += step;
    }
}

fn neon(ui: &Ui, palette: &Palette, rect: Rect) {
    let painter = ui.painter();
    let bands = 28;
    for index in 0..bands {
        let t = index as f32 / bands as f32;
        let color = mix(palette.bg, palette.accent, 0.045 * (1.0 - t));
        let y0 = rect.top() + rect.height() * (index as f32 / bands as f32);
        let y1 = rect.top() + rect.height() * ((index + 1) as f32 / bands as f32) + 1.0;
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(rect.left(), y0), egui::pos2(rect.right(), y1)),
            0.0,
            color,
        );
    }
}
