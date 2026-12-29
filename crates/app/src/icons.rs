//! Small drawings of goods, chosen per good in the pack.

use eframe::egui::{self, Color32, Pos2, Stroke, Vec2};
use sim_core::config::Icon;

/// Draws `icon` centred on `at`, `r` being half its width, on a pale disc that
/// keeps it clear of the ground under it.
pub fn draw(painter: &egui::Painter, icon: Icon, at: Pos2, r: f32, color: Color32) {
    painter.circle_filled(at, r * 1.25, Color32::from_white_alpha(225));
    draw_bare(painter, icon, at, r, color);
}

/// The drawing alone.
pub fn draw_bare(painter: &egui::Painter, icon: Icon, at: Pos2, r: f32, color: Color32) {
    let p = |x: f32, y: f32| at + Vec2::new(x, y) * r;
    let edge = Stroke::new((r * 0.12).max(0.8), Color32::BLACK);
    let shape = |points: &[(f32, f32)]| {
        let points = points.iter().map(|&(x, y)| p(x, y)).collect();
        painter.add(egui::Shape::convex_polygon(points, color, edge));
    };
    let line = |a: (f32, f32), b: (f32, f32), stroke: Stroke| {
        painter.line_segment([p(a.0, a.1), p(b.0, b.1)], stroke);
    };
    match icon {
        Icon::Log => {
            for y in [-0.35, 0.35] {
                shape(&[(-0.85, y - 0.28), (0.6, y - 0.28), (0.6, y + 0.28), (-0.85, y + 0.28)]);
                painter.circle(p(0.6, y), r * 0.28, Color32::from_rgb(222, 196, 150), edge);
            }
        }
        Icon::Sheaf => {
            let stalk = Stroke::new((r * 0.16).max(1.0), Color32::from_rgb(130, 100, 20));
            for x in [-0.6, 0.0, 0.6] {
                line((x * 0.3, 0.9), (x, -0.4), stalk);
                painter.circle(p(x, -0.55), r * 0.26, color, edge);
            }
            line((-0.45, 0.35), (0.45, 0.35), edge);
        }
        Icon::Loaf => {
            shape(&[(-0.9, 0.5), (-0.9, 0.0), (-0.5, -0.5), (0.5, -0.5), (0.9, 0.0), (0.9, 0.5)]);
            for x in [-0.35, 0.15] {
                line((x, -0.4), (x + 0.25, 0.0), edge);
            }
        }
        Icon::Fish => {
            shape(&[(-0.9, 0.0), (-0.4, -0.45), (0.2, -0.3), (0.5, 0.0), (0.2, 0.3), (-0.4, 0.45)]);
            shape(&[(0.4, 0.0), (0.95, -0.45), (0.95, 0.45)]);
            painter.circle_filled(p(-0.5, -0.08), (r * 0.09).max(0.8), Color32::BLACK);
        }
        Icon::Crystal => shape(&[(0.0, -0.9), (0.7, -0.2), (0.4, 0.8), (-0.4, 0.8), (-0.7, -0.2)]),
        Icon::Barrel => {
            shape(&[(-0.45, -0.85), (0.45, -0.85), (0.75, 0.0), (0.45, 0.85), (-0.45, 0.85), (-0.75, 0.0)]);
            line((-0.66, -0.3), (0.66, -0.3), edge);
            line((-0.66, 0.3), (0.66, 0.3), edge);
        }
        Icon::Fleece => {
            for (x, y) in [(-0.45, 0.2), (0.45, 0.2), (0.0, -0.3), (0.0, 0.3)] {
                painter.circle(p(x, y), r * 0.45, color, edge);
            }
        }
        Icon::Bolt => {
            shape(&[(-0.85, -0.45), (0.85, -0.45), (0.85, 0.45), (-0.85, 0.45)]);
            for x in [-0.4, 0.0, 0.4] {
                line((x, -0.45), (x, 0.45), edge);
            }
        }
        Icon::Pelt => {
            shape(&[(-0.4, -0.6), (0.4, -0.6), (0.5, 0.5), (-0.5, 0.5)]);
            for (a, b) in [((-0.4, -0.5), (-0.9, -0.85)), ((0.4, -0.5), (0.9, -0.85)), ((-0.45, 0.4), (-0.9, 0.85)), ((0.45, 0.4), (0.9, 0.85))] {
                line(a, b, Stroke::new((r * 0.22).max(1.2), color));
            }
        }
        Icon::Tool => {
            line((-0.6, 0.8), (0.3, -0.3), Stroke::new((r * 0.22).max(1.2), Color32::from_rgb(110, 75, 40)));
            shape(&[(-0.1, -0.9), (0.9, 0.0), (0.6, 0.3), (-0.4, -0.6)]);
        }
        Icon::Lump => shape(&[(-0.8, 0.5), (-0.5, -0.4), (0.1, -0.7), (0.8, -0.1), (0.6, 0.6)]),
    }
}
