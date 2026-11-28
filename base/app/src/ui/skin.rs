//! Skin-level decoration painted behind page content.
//!
//! Colours, radii and spacing live in `Palette` / `Density`; this module adds
//! the few non-colour signatures a pack needs without touching the page layout:
//! the Genshin gold corners, the ZZZ hazard strip, the Neon aurora wash and the
//! Custom wallpaper layer. Everything is painted once per frame before the page
//! and is clipped to the central panel.

use crate::model::ThemePack;
use crate::theme::{mix, with_alpha, Palette};
use eframe::egui::{self, Color32, Rect, Shape, Stroke, Ui};

pub fn paint_content(ui: &Ui, palette: &Palette, custom_texture: Option<&egui::TextureHandle>) {
    let rect = ui.max_rect();
    match palette.pack {
        ThemePack::Classic => {}
        ThemePack::Genshin => genshin(ui, palette, rect),
        ThemePack::Zzz => zzz(ui, palette, rect),
        ThemePack::Neon => neon(ui, palette, rect),
        ThemePack::Soft => {}
        ThemePack::Custom => custom(ui, palette, rect, custom_texture),
    }
}

fn custom(ui: &Ui, palette: &Palette, rect: Rect, texture: Option<&egui::TextureHandle>) {
    let painter = ui.painter();
    if let Some(texture) = texture {
        painter.image(
            texture.id(),
            rect,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    painter.rect_filled(rect, 0.0, with_alpha(palette.bg, 196));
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
