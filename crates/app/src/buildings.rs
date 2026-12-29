//! The salt pans, which are drawn by hand: flat ground with no sprite.

use crate::art::{self, INK, jitter};
use crate::plan::Plot;
use crate::{hex, icons};
use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};
use sim_core::config::Icon;

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t) as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// How the picture is to be drawn this frame.
pub struct Light {
    pub winter: f32,
    pub time: f64,
}

/// `busy` is the share of its capacity at work, `hands` how many of the workers
/// are drawn.
#[allow(clippy::too_many_arguments)]
pub fn saltpan(p: &Painter, plot: &Plot, icon: Icon, good: &str, coat: &str, busy: f32, hands: usize, light: &Light) {
    let (at, w, d) = (plot.at, plot.w, plot.d);
    // An uneven patch of worked ground.
    let fill = Color32::from_rgb(186, 172, 140);
    let corners: Vec<Pos2> = [(-0.55, 0.0), (0.5, 0.04), (0.62, -0.45), (0.45, -0.98), (-0.3, -1.05), (-0.58, -0.6)]
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| {
            let shake = (jitter(plot.seed + i, 64) - 0.5) * 0.12;
            at + Vec2::new((x + shake) * w, (y + shake) * d * 1.2)
        })
        .collect();
    let mut ground = Mesh::default();
    corners.iter().for_each(|&c| ground.colored_vertex(c, mix(fill, Color32::WHITE, light.winter * 0.6)));
    (2..corners.len() as u32).for_each(|i| ground.add_triangle(0, i - 1, i));
    p.add(Shape::mesh(ground));
    p.add(Shape::closed_line(corners, Stroke::new(1.0, mix(fill, INK, 0.5))));
    let edge = Stroke::new((w * 0.02).clamp(0.5, 1.2), INK);
    for i in 0..6 {
        let c = at + Vec2::new(-w * 0.3 + (i % 3) as f32 * w * 0.3, -d * 0.28 - (i / 3) as f32 * d * 0.42);
        let full = if (i as f32) < busy * 6.0 { Color32::from_rgb(214, 232, 240) } else { Color32::from_rgb(150, 190, 205) };
        p.rect(Rect::from_center_size(c, Vec2::new(w * 0.25, d * 0.3)), 2.0, full, edge, StrokeKind::Inside);
    }
    for i in 0..(busy * 3.0) as usize {
        icons::draw(p, icon, at + Vec2::new(w * 0.44, -d * 0.2 * i as f32 - 4.0), w * 0.055, hex(good));
    }
    // The hands stand in the open.
    for k in 0..hands {
        let spot = at + Vec2::new((jitter(plot.seed + k, 65) - 0.5) * w * 0.8, -jitter(plot.seed + k, 66) * d * 0.8);
        let step = ((light.time * 4.0) as f32 + (plot.seed + k) as f32).sin() * busy;
        art::person(p, spot, w * 0.2, hex(coat), step, plot.seed + k);
    }
}
