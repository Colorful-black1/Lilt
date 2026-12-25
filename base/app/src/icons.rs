use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Play,
    Pause,
    Prev,
    Next,
    Shuffle,
    Repeat,
    RepeatOne,
    Search,
    Settings,
    Heart,
    Folder,
    Music,
    Queue,
    PlaylistAdd,
    PlaylistPlay,
    Volume,
    VolumeMute,
    Close,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    ChevronDown,
    Plus,
    More,
    Theme,
    Refresh,
    Check,
    Grip,
    Clock,
    Tag,
    Trash,
    List,
    Grid,
    Expand,
    Download,
    Upload,
    Bookmark,
    Disc,
    Gauge,
    Edit,
    Home,
    Sparkle,
    Library,
    Locate,
    ToTop,
    Lock,
    Unlock,
    Link,
    MiniPlayer,
    DesktopLyrics,
    Menu,
    PanelRight,
    Sliders,
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32, thickness: f32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let h = s * 0.5;
    let stroke = Stroke::new(thickness.max(1.0), color);
    let line = |a: (f32, f32), b: (f32, f32)| {
        painter.line_segment(
            [
                Pos2::new(c.x + a.0 * h, c.y + a.1 * h),
                Pos2::new(c.x + b.0 * h, c.y + b.1 * h),
            ],
            stroke,
        );
    };
    let poly = |points: &[(f32, f32)]| {
        let points: Vec<Pos2> = points
            .iter()
            .map(|(x, y)| Pos2::new(c.x + x * h, c.y + y * h))
            .collect();
        painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
    };
    match icon {
        Icon::Play => poly(&[(-0.36, -0.52), (0.52, 0.0), (-0.36, 0.52)]),
        Icon::Pause => {
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.42 * h, c.y - 0.48 * h),
                    Pos2::new(c.x - 0.12 * h, c.y + 0.48 * h),
                ),
                2.0,
                color,
            );
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(c.x + 0.12 * h, c.y - 0.48 * h),
                    Pos2::new(c.x + 0.42 * h, c.y + 0.48 * h),
                ),
                2.0,
                color,
            );
        }
        Icon::Prev => {
            poly(&[(-0.48, 0.0), (0.24, -0.44), (0.24, 0.44)]);
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.54 * h, c.y - 0.44 * h),
                    Pos2::new(c.x - 0.42 * h, c.y + 0.44 * h),
                ),
                1.5,
                color,
            );
        }
        Icon::Next => {
            poly(&[(0.48, 0.0), (-0.24, -0.44), (-0.24, 0.44)]);
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(c.x + 0.42 * h, c.y - 0.44 * h),
                    Pos2::new(c.x + 0.54 * h, c.y + 0.44 * h),
                ),
                1.5,
                color,
            );
        }
        Icon::Shuffle => {
            let path1 = [
                Pos2::new(c.x - 0.62 * h, c.y - 0.36 * h),
                Pos2::new(c.x - 0.26 * h, c.y - 0.36 * h),
                Pos2::new(c.x + 0.30 * h, c.y + 0.34 * h),
                Pos2::new(c.x + 0.54 * h, c.y + 0.34 * h),
            ];
            let path2 = [
                Pos2::new(c.x - 0.62 * h, c.y + 0.36 * h),
                Pos2::new(c.x - 0.26 * h, c.y + 0.36 * h),
                Pos2::new(c.x + 0.30 * h, c.y - 0.34 * h),
                Pos2::new(c.x + 0.54 * h, c.y - 0.34 * h),
            ];
            painter.add(Shape::line(path1.to_vec(), stroke));
            painter.add(Shape::line(path2.to_vec(), stroke));
            for (x, y, dir) in [(0.54, 0.34, 1.0), (0.54, -0.34, 1.0)] {
                let tip = Pos2::new(c.x + x * h, c.y + y * h);
                painter.add(Shape::convex_polygon(
                    vec![
                        tip,
                        Pos2::new(tip.x - 0.15 * h, tip.y - 0.14 * h * dir),
                        Pos2::new(tip.x - 0.15 * h, tip.y + 0.14 * h * dir),
                    ],
                    color,
                    Stroke::NONE,
                ));
            }
        }
        Icon::Repeat | Icon::RepeatOne => {
            let r = Rect::from_center_size(c, Vec2::splat(s * 0.7));
            painter.rect_stroke(r, 5.0, stroke, StrokeKind::Inside);
            let tip = Pos2::new(r.right() - 1.0, r.top() + 1.0);
            painter.add(Shape::convex_polygon(
                vec![
                    tip,
                    Pos2::new(tip.x - 0.20 * h, tip.y + 0.02 * h),
                    Pos2::new(tip.x + 0.02 * h, tip.y + 0.24 * h),
                ],
                color,
                Stroke::NONE,
            ));
            if icon == Icon::RepeatOne {
                painter.text(
                    c,
                    Align2::CENTER_CENTER,
                    "1",
                    FontId::monospace(s * 0.34),
                    color,
                );
            }
        }
        Icon::Search => {
            painter.circle_stroke(Pos2::new(c.x - 0.10 * h, c.y - 0.10 * h), h * 0.38, stroke);
            line((0.20, 0.20), (0.55, 0.55));
        }
        Icon::Settings => {
            let radius = h * 0.32;
            painter.circle_stroke(c, radius, stroke);
            painter.circle_stroke(c, h * 0.10, stroke);
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::TAU / 8.0;
                let (sin, cos) = angle.sin_cos();
                line((cos * 0.46, sin * 0.46), (cos * 0.63, sin * 0.63));
            }
        }
        Icon::Heart => {
            let mut points = Vec::new();
            for i in 0..48 {
                let t = i as f32 / 48.0 * std::f32::consts::TAU;
                let x = 16.0 * t.sin().powi(3);
                let y = -(13.0 * t.cos()
                    - 5.0 * (2.0 * t).cos()
                    - 2.0 * (3.0 * t).cos()
                    - (4.0 * t).cos());
                points.push(Pos2::new(
                    c.x + x / 16.0 * h * 0.68,
                    c.y + y / 17.0 * h * 0.68,
                ));
            }
            painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
        }
        Icon::Folder => {
            let tab = Rect::from_min_size(
                Pos2::new(c.x - 0.58 * h, c.y - 0.45 * h),
                Vec2::new(0.42 * h, 0.18 * h),
            );
            painter.rect_filled(tab, 2.0, color);
            let body = Rect::from_min_max(
                Pos2::new(c.x - 0.58 * h, c.y - 0.34 * h),
                Pos2::new(c.x + 0.58 * h, c.y + 0.40 * h),
            );
            painter.rect_filled(body, 3.0, color);
            painter.rect_stroke(
                body.shrink(0.0),
                3.0,
                Stroke::new(thickness * 0.8, Color32::from_black_alpha(40)),
                StrokeKind::Inside,
            );
        }
        Icon::Music => {
            let stem_x = c.x + 0.16 * h;
            painter.line_segment(
                [
                    Pos2::new(stem_x, c.y - 0.44 * h),
                    Pos2::new(stem_x, c.y + 0.24 * h),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(stem_x, c.y - 0.44 * h),
                    Pos2::new(stem_x + 0.34 * h, c.y - 0.32 * h),
                ],
                stroke,
            );
            painter.circle_filled(Pos2::new(c.x - 0.04 * h, c.y + 0.28 * h), h * 0.18, color);
        }
        Icon::Queue => {
            for (i, y) in [-0.34, 0.0, 0.34].iter().enumerate() {
                let x = -0.50;
                painter.circle_filled(Pos2::new(c.x + x * h, c.y + y * h), h * 0.055, color);
                line((x + 0.18, *y), (0.50, *y));
                let _ = i;
            }
        }
        Icon::PlaylistAdd => {
            for y in [-0.36, 0.0, 0.36] {
                line((-0.52, y), (0.08, y));
            }
            line((0.34, 0.02), (0.34, 0.50));
            line((0.10, 0.26), (0.58, 0.26));
        }
        Icon::PlaylistPlay => {
            // Three queue lines plus a play triangle, matching the weight of
            // `PlaylistAdd` so the two "list" icons read as a pair.
            for y in [-0.38, 0.0, 0.38] {
                line((-0.56, y), (0.0, y));
            }
            poly(&[(0.08, -0.30), (0.54, 0.0), (0.08, 0.30)]);
        }
        Icon::Volume | Icon::VolumeMute => {
            poly(&[
                (-0.56, -0.18),
                (-0.32, -0.18),
                (-0.06, -0.42),
                (-0.06, 0.42),
                (-0.32, 0.18),
                (-0.56, 0.18),
            ]);
            if icon == Icon::Volume {
                for radius in [0.36, 0.55] {
                    let mut points = Vec::new();
                    for i in 0..12 {
                        let angle = -0.75 + i as f32 * 1.5 / 11.0;
                        points.push(Pos2::new(
                            c.x + angle.cos() * h * radius - 0.02 * h,
                            c.y + angle.sin() * h * radius,
                        ));
                    }
                    painter.add(Shape::line(points, Stroke::new(thickness * 0.8, color)));
                }
            } else {
                line((0.18, -0.16), (0.52, 0.16));
                line((0.52, -0.16), (0.18, 0.16));
            }
        }
        Icon::Close => {
            line((-0.40, -0.40), (0.40, 0.40));
            line((0.40, -0.40), (-0.40, 0.40));
        }
        Icon::ChevronLeft => {
            line((0.16, -0.40), (-0.22, 0.0));
            line((-0.22, 0.0), (0.16, 0.40));
        }
        Icon::ChevronRight => {
            line((-0.16, -0.40), (0.22, 0.0));
            line((0.22, 0.0), (-0.16, 0.40));
        }
        Icon::ChevronUp => {
            line((-0.40, 0.16), (0.0, -0.22));
            line((0.0, -0.22), (0.40, 0.16));
        }
        Icon::ChevronDown => {
            line((-0.40, -0.16), (0.0, 0.22));
            line((0.0, 0.22), (0.40, -0.16));
        }
        Icon::Plus => {
            line((-0.36, 0.0), (0.36, 0.0));
            line((0.0, -0.36), (0.0, 0.36));
        }
        Icon::More => {
            for x in [-0.36, 0.0, 0.36] {
                painter.circle_filled(Pos2::new(c.x + x * h, c.y), h * 0.075, color);
            }
        }
        Icon::Theme => {
            painter.circle_stroke(c, h * 0.26, stroke);
            for i in 0..8 {
                let angle = i as f32 * std::f32::consts::TAU / 8.0;
                let (sin, cos) = angle.sin_cos();
                line((cos * 0.40, sin * 0.40), (cos * 0.58, sin * 0.58));
            }
        }
        Icon::Refresh => {
            let mut points = Vec::new();
            for i in 0..28 {
                let angle = 0.5 + i as f32 * 5.2 / 27.0;
                points.push(Pos2::new(
                    c.x + angle.cos() * h * 0.44,
                    c.y + angle.sin() * h * 0.44,
                ));
            }
            painter.add(Shape::line(points, stroke));
            let tip = Pos2::new(c.x + 0.44 * h, c.y + 0.22 * h);
            painter.add(Shape::convex_polygon(
                vec![
                    tip,
                    Pos2::new(tip.x - 0.18 * h, tip.y - 0.06 * h),
                    Pos2::new(tip.x - 0.03 * h, tip.y - 0.20 * h),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Check => {
            line((-0.42, 0.02), (-0.10, 0.34));
            line((-0.10, 0.34), (0.44, -0.34));
        }
        Icon::Grip => {
            for x in [-0.20, 0.20] {
                for y in [-0.34, 0.0, 0.34] {
                    painter.circle_filled(Pos2::new(c.x + x * h, c.y + y * h), h * 0.06, color);
                }
            }
        }
        Icon::Clock => {
            painter.circle_stroke(c, h * 0.46, stroke);
            line((0.0, 0.0), (0.0, -0.30));
            line((0.0, 0.0), (0.24, 0.12));
        }
        Icon::Tag => {
            let mut points = Vec::new();
            points.push(Pos2::new(c.x - 0.52 * h, c.y - 0.52 * h));
            points.push(Pos2::new(c.x + 0.06 * h, c.y - 0.52 * h));
            points.push(Pos2::new(c.x + 0.52 * h, c.y - 0.04 * h));
            points.push(Pos2::new(c.x + 0.04 * h, c.y + 0.52 * h));
            points.push(Pos2::new(c.x - 0.52 * h, c.y + 0.02 * h));
            painter.add(Shape::convex_polygon(
                points,
                Color32::TRANSPARENT,
                Stroke::new(thickness, color),
            ));
            painter.circle_filled(Pos2::new(c.x - 0.26 * h, c.y - 0.26 * h), h * 0.07, color);
        }
        Icon::Trash => {
            let body = Rect::from_min_max(
                Pos2::new(c.x - 0.34 * h, c.y - 0.24 * h),
                Pos2::new(c.x + 0.34 * h, c.y + 0.48 * h),
            );
            painter.rect_stroke(body, 3.0, stroke, StrokeKind::Inside);
            line((-0.46, -0.34), (0.46, -0.34));
            line((-0.16, -0.48), (0.16, -0.48));
            line((-0.14, -0.14), (-0.14, 0.36));
            line((0.14, -0.14), (0.14, 0.36));
        }
        Icon::List => {
            for y in [-0.34, 0.0, 0.34] {
                line((-0.44, y), (0.46, y));
            }
        }
        Icon::Grid => {
            let size = Vec2::splat(h * 0.34);
            for x in [-0.42, 0.08] {
                for y in [-0.42, 0.08] {
                    painter.rect_filled(
                        Rect::from_min_size(Pos2::new(c.x + x * h, c.y + y * h), size),
                        2.0,
                        color,
                    );
                }
            }
        }
        Icon::Expand => {
            line((-0.42, -0.04), (-0.42, -0.42));
            line((-0.42, -0.42), (-0.04, -0.42));
            line((0.42, 0.04), (0.42, 0.42));
            line((0.42, 0.42), (0.04, 0.42));
        }
        Icon::Download => {
            line((0.0, -0.46), (0.0, 0.22));
            line((-0.26, -0.02), (0.0, 0.24));
            line((0.26, -0.02), (0.0, 0.24));
            line((-0.44, 0.42), (0.44, 0.42));
        }
        Icon::Link => {
            painter.circle_stroke(Pos2::new(c.x - 0.25 * h, c.y - 0.25 * h), 0.28 * h, stroke);
            painter.circle_stroke(Pos2::new(c.x + 0.25 * h, c.y + 0.25 * h), 0.28 * h, stroke);
            line((-0.2, -0.2), (0.2, 0.2));
        }
        Icon::Upload => {
            line((0.0, 0.44), (0.0, -0.24));
            line((-0.26, 0.02), (0.0, -0.28));
            line((0.26, 0.02), (0.0, -0.28));
            line((-0.44, -0.44), (0.44, -0.44));
        }
        Icon::Bookmark => {
            let points = [
                (-0.34, -0.46),
                (0.34, -0.46),
                (0.34, 0.44),
                (0.0, 0.18),
                (-0.34, 0.44),
            ];
            poly(&points);
        }
        Icon::Disc => {
            painter.circle_stroke(c, h * 0.46, stroke);
            painter.circle_stroke(c, h * 0.12, stroke);
            painter.circle_filled(c, h * 0.04, color);
        }
        Icon::Gauge => {
            let mut points = Vec::new();
            for i in 0..20 {
                let angle = std::f32::consts::PI + i as f32 * std::f32::consts::PI / 19.0;
                points.push(Pos2::new(
                    c.x + angle.cos() * h * 0.46,
                    c.y + angle.sin() * h * 0.46 + 0.12 * h,
                ));
            }
            painter.add(Shape::line(points, stroke));
            line((0.0, 0.12), (0.26, -0.22));
        }
        Icon::Edit => {
            line((-0.44, 0.44), (-0.32, 0.10));
            line((-0.32, 0.10), (0.24, -0.46));
            line((0.24, -0.46), (0.44, -0.26));
            line((0.44, -0.26), (-0.12, 0.30));
            line((-0.12, 0.30), (-0.44, 0.44));
        }
        Icon::Home => {
            poly(&[(0.0, -0.48), (0.52, -0.02), (-0.52, -0.02)]);
            painter.rect_stroke(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.34 * h, c.y - 0.04 * h),
                    Pos2::new(c.x + 0.34 * h, c.y + 0.46 * h),
                ),
                2.0,
                stroke,
                StrokeKind::Inside,
            );
        }
        Icon::Sparkle => {
            for (rot, scale) in [(0.0f32, 0.48f32), (0.785f32, 0.24f32)] {
                let points = [
                    Pos2::new(c.x + rot.cos() * scale * h, c.y + rot.sin() * scale * h),
                    Pos2::new(
                        c.x + (rot + 1.57).cos() * scale * 0.28 * h,
                        c.y + (rot + 1.57).sin() * scale * 0.28 * h,
                    ),
                    Pos2::new(c.x - rot.cos() * scale * h, c.y - rot.sin() * scale * h),
                    Pos2::new(
                        c.x - (rot + 1.57).cos() * scale * 0.28 * h,
                        c.y - (rot + 1.57).sin() * scale * 0.28 * h,
                    ),
                ];
                painter.add(Shape::convex_polygon(points.to_vec(), color, Stroke::NONE));
            }
        }
        Icon::Library => {
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.48 * h, c.y - 0.44 * h),
                    Pos2::new(c.x - 0.32 * h, c.y + 0.44 * h),
                ),
                1.5,
                color,
            );
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.20 * h, c.y - 0.44 * h),
                    Pos2::new(c.x - 0.04 * h, c.y + 0.44 * h),
                ),
                1.5,
                color,
            );
            line((0.14, -0.44), (0.34, 0.44));
        }
        Icon::Locate => {
            painter.circle_stroke(c, h * 0.34, stroke);
            painter.circle_filled(c, h * 0.09, color);
            line((-0.62, 0.0), (-0.40, 0.0));
            line((0.40, 0.0), (0.62, 0.0));
            line((0.0, -0.62), (0.0, -0.40));
            line((0.0, 0.40), (0.0, 0.62));
        }
        Icon::ToTop => {
            // Vertical-align-top glyph: a short bar pinned near the top with an
            // upward arrow (shaft + chevron tip) beneath it.
            line((-0.40, -0.46), (0.40, -0.46));
            line((0.0, -0.22), (0.0, 0.46));
            line((-0.26, 0.02), (0.0, -0.26));
            line((0.26, 0.02), (0.0, -0.26));
        }
        Icon::Lock => {
            painter.rect_stroke(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.36 * h, c.y - 0.04 * h),
                    Pos2::new(c.x + 0.36 * h, c.y + 0.46 * h),
                ),
                3.0,
                stroke,
                StrokeKind::Inside,
            );
            let mut shackle = Vec::new();
            for i in 0..16 {
                let angle = std::f32::consts::PI + i as f32 * std::f32::consts::PI / 15.0;
                shackle.push(Pos2::new(
                    c.x + angle.cos() * h * 0.24,
                    c.y - 0.04 * h + angle.sin() * h * 0.24,
                ));
            }
            painter.add(Shape::line(shackle, stroke));
        }
        Icon::Unlock => {
            painter.rect_stroke(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.36 * h, c.y - 0.04 * h),
                    Pos2::new(c.x + 0.36 * h, c.y + 0.46 * h),
                ),
                3.0,
                stroke,
                StrokeKind::Inside,
            );
            line((-0.24, -0.04), (-0.24, -0.26));
            line((-0.24, -0.26), (0.02, -0.46));
            line((0.02, -0.46), (0.26, -0.30));
        }
        Icon::MiniPlayer => {
            painter.rect_stroke(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.52 * h, c.y - 0.38 * h),
                    Pos2::new(c.x + 0.52 * h, c.y + 0.38 * h),
                ),
                3.0,
                stroke,
                StrokeKind::Inside,
            );
            painter.rect_filled(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.36 * h, c.y + 0.14 * h),
                    Pos2::new(c.x + 0.36 * h, c.y + 0.22 * h),
                ),
                1.5,
                color,
            );
            painter.circle_filled(Pos2::new(c.x, c.y + 0.02 * h), h * 0.09, color);
        }
        Icon::DesktopLyrics => {
            painter.rect_stroke(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.52 * h, c.y - 0.38 * h),
                    Pos2::new(c.x + 0.52 * h, c.y + 0.38 * h),
                ),
                3.0,
                stroke,
                StrokeKind::Inside,
            );
            line((-0.30, 0.12), (0.30, 0.12));
            line((-0.20, 0.28), (0.20, 0.28));
            line((-0.20, -0.16), (0.20, -0.16));
        }
        Icon::Menu => {
            line((-0.56, -0.36), (0.56, -0.36));
            line((-0.56, 0.0), (0.56, 0.0));
            line((-0.56, 0.36), (0.56, 0.36));
        }
        Icon::PanelRight => {
            painter.rect_stroke(
                Rect::from_min_max(
                    Pos2::new(c.x - 0.52 * h, c.y - 0.42 * h),
                    Pos2::new(c.x + 0.52 * h, c.y + 0.42 * h),
                ),
                3.0,
                stroke,
                StrokeKind::Inside,
            );
            line((0.16, -0.42), (0.16, 0.42));
        }
        Icon::Sliders => {
            line((-0.38, -0.52), (-0.38, 0.52));
            line((0.0, -0.52), (0.0, 0.52));
            line((0.38, -0.52), (0.38, 0.52));
            for (x, y) in [(-0.38, -0.18), (0.0, 0.22), (0.38, -0.08)] {
                painter.rect_filled(
                    Rect::from_center_size(
                        Pos2::new(c.x + x * h, c.y + y * h),
                        Vec2::splat(h * 0.28),
                    ),
                    1.5,
                    color,
                );
            }
        }
    }
}

pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    tooltip: &str,
) -> egui::Response {
    icon_button_with(ui, icon, size, color, hover, tooltip, 1.0, false)
}

/// Same as [`icon_button`], but the hover inset, corner radius and icon stroke
/// scale with the button so desktop-lyrics controls zoom together with the
/// card.
pub fn icon_button_scaled(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    tooltip: &str,
    scale: f32,
) -> egui::Response {
    icon_button_with(ui, icon, size, color, hover, tooltip, scale, false)
}

/// An icon button that stands for a state, not a one-shot action: when
/// `active` it keeps a lit plate in the icon colour, so on/off is visible
/// without hovering first.
pub fn icon_button_toggle(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    tooltip: &str,
    active: bool,
) -> egui::Response {
    icon_button_with(ui, icon, size, color, hover, tooltip, 1.0, active)
}

/// Same as [`icon_button_toggle`] with a scale factor, for the desktop-lyrics
/// pill that zooms with the card.
pub fn icon_button_toggle_scaled(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    tooltip: &str,
    scale: f32,
    active: bool,
) -> egui::Response {
    icon_button_with(ui, icon, size, color, hover, tooltip, scale, active)
}

#[allow(clippy::too_many_arguments)]
pub fn icon_button_with(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    color: Color32,
    hover: Color32,
    tooltip: &str,
    scale: f32,
    active: bool,
) -> egui::Response {
    let scale = scale.max(0.01);
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    let lit = active || response.hovered() || response.has_focus();
    if lit {
        // A toggle keeps a stronger plate than plain hover, tinted by the icon
        // colour: red for a liked heart, white on the dark lyrics pill.
        let plate = if active {
            crate::theme::mix(hover, color, 0.42)
        } else {
            hover
        };
        ui.painter().rect_filled(
            rect.shrink((1.0 * scale).min(size * 0.1)),
            7.0 * scale,
            plate,
        );
    }
    // Key the animation by the response, not the surrounding `Ui`: egui keeps
    // one scalar per id and integrates it once per frame, so a shared id made
    // only the first button of a row respond to a press.
    let press = ui.ctx().animate_bool_with_time(
        response.id.with("icon-press"),
        response.is_pointer_button_down_on(),
        crate::ui::motion::PRESS_SECONDS,
    );
    let icon_scale = 1.0 - press * 0.12;
    paint(
        ui.painter(),
        Rect::from_center_size(
            rect.center(),
            Vec2::splat((size * 0.52 * icon_scale).max(0.5)),
        ),
        icon,
        color,
        (1.6 * scale).max(0.3),
    );
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            7.0 * scale,
            Stroke::new(1.5 * scale, color),
            StrokeKind::Inside,
        );
    }
    if !tooltip.is_empty() {
        response.clone().on_hover_text(tooltip)
    } else {
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn painted_shapes(icon: Icon) -> Vec<Shape> {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                paint(
                    ui.painter(),
                    Rect::from_min_size(Pos2::ZERO, Vec2::splat(32.0)),
                    icon,
                    Color32::WHITE,
                    2.0,
                );
            });
        });
        // This test only inspects shapes. The default font texture delta is
        // still pending because no painter applied it, and epaint 0.37 asserts
        // that a dropped TexturesDelta was explicitly cleared.
        output.textures_delta.clear();
        output
            .shapes
            .into_iter()
            .map(|clipped| clipped.shape)
            .collect()
    }

    /// The single playback-mode control shows this icon for in-order play; it
    /// must read as "queue + play", not as an empty or broken glyph.
    #[test]
    fn playlist_play_icon_draws_three_lines_and_a_triangle() {
        let shapes = painted_shapes(Icon::PlaylistPlay);
        let lines = shapes
            .iter()
            .filter(|shape| matches!(shape, Shape::LineSegment { .. }))
            .count();
        let triangles = shapes
            .iter()
            .filter(|shape| matches!(shape, Shape::Path(_)))
            .count();
        assert_eq!(lines, 3, "one line per queue row");
        assert_eq!(triangles, 1, "play triangle");
    }
}
