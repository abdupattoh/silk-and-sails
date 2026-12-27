//! Drawings for the map and the town scene. All plain shapes, so no image
//! files are needed.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use sim_core::Terrain;

pub const INK: Color32 = Color32::from_rgb(55, 40, 30);

pub fn poly(painter: &Painter, points: Vec<Pos2>, fill: Color32, edge: Stroke) {
    painter.add(Shape::convex_polygon(points, fill, edge));
}

/// A number from 0 to 1 that is the same every time for the same seed.
pub fn jitter(seed: usize, salt: u32) -> f32 {
    let x = (seed as u32).wrapping_mul(2_654_435_761).wrapping_add(salt.wrapping_mul(40_503));
    ((x ^ (x >> 15)).wrapping_mul(2_246_822_519) >> 8) as f32 / 16_777_216.0
}

/// Trees, peaks, furrows and waves, once tiles are big enough to hold them.
pub fn terrain(painter: &Painter, kind: Terrain, rect: Rect, seed: usize) {
    let s = rect.width();
    let at = |x: f32, y: f32| rect.min + Vec2::new(x, y) * s;
    let (a, b) = (jitter(seed, 1), jitter(seed, 2));
    match kind {
        Terrain::Forest => {
            for (i, (x, y)) in [(0.25, 0.45), (0.68, 0.7), (0.62, 0.28)].into_iter().enumerate() {
                if i == 2 && a < 0.4 {
                    continue;
                }
                let (x, y) = (x + (a - 0.5) * 0.2, y + (b - 0.5) * 0.2);
                painter.line_segment([at(x, y), at(x, y + 0.14)], Stroke::new(s * 0.04, INK));
                poly(painter, vec![at(x, y - 0.28), at(x + 0.17, y + 0.04), at(x - 0.17, y + 0.04)],
                    Color32::from_rgb(66, 108, 68), Stroke::NONE);
            }
        }
        Terrain::Hills => {
            let (x, y) = (0.3 + a * 0.4, 0.55 + (b - 0.5) * 0.3);
            let points = (0..=8).map(|k| {
                let t = k as f32 / 8.0;
                at(x - 0.28 + 0.56 * t, y - (t * std::f32::consts::PI).sin() * 0.22)
            });
            painter.add(Shape::line(points.collect(), Stroke::new(s * 0.05, Color32::from_rgb(140, 118, 82))));
        }
        Terrain::Mountain => {
            let top = at(0.5 + (a - 0.5) * 0.3, 0.1);
            poly(painter, vec![top, at(0.92, 0.85), at(0.08, 0.85)], Color32::from_rgb(132, 118, 108), Stroke::NONE);
            let (l, r) = (top.lerp(at(0.08, 0.85), 0.3), top.lerp(at(0.92, 0.85), 0.3));
            poly(painter, vec![top, r, l], Color32::from_gray(235), Stroke::NONE);
        }
        Terrain::Fertile => {
            for k in 0..3 {
                let y = 0.25 + k as f32 * 0.25;
                painter.line_segment([at(0.15, y + 0.05 * a), at(0.85, y - 0.05 * a)],
                    Stroke::new(s * 0.05, Color32::from_rgb(168, 184, 96)));
            }
        }
        Terrain::Plain if a < 0.3 => {
            let tuft = Stroke::new(s * 0.035, Color32::from_rgb(160, 170, 110));
            let (x, y) = (0.2 + b * 0.6, 0.6);
            for d in [-0.08, 0.0, 0.08] {
                painter.line_segment([at(x, y), at(x + d, y - 0.14)], tuft);
            }
        }
        Terrain::Sea | Terrain::River if a < 0.35 => {
            let (x, y) = (0.15 + b * 0.4, 0.3 + a);
            let wave = [at(x, y), at(x + 0.1, y - 0.07), at(x + 0.2, y), at(x + 0.3, y - 0.07), at(x + 0.4, y)];
            painter.add(Shape::line(wave.to_vec(), Stroke::new(s * 0.035, Color32::from_white_alpha(130))));
        }
        _ => {}
    }
}

/// A house `w` wide standing on `base`. An empty one has a holed, grey roof.
pub fn house(painter: &Painter, base: Pos2, w: f32, roof: Color32, lived: bool) {
    let h = w * 0.55;
    let edge = Stroke::new((w * 0.04).clamp(0.4, 1.5), INK);
    let wall = if lived { Color32::from_rgb(238, 224, 196) } else { Color32::from_gray(170) };
    let body = Rect::from_min_max(base - Vec2::new(w / 2.0, h), base + Vec2::new(w / 2.0, 0.0));
    painter.rect(body, 0.0, wall, edge, egui::StrokeKind::Inside);
    let roof = if lived { roof } else { Color32::from_gray(115) };
    let (l, r) = (body.left_top() - Vec2::new(w * 0.08, 0.0), body.right_top() + Vec2::new(w * 0.08, 0.0));
    let top = Pos2::new(base.x, body.top() - w * 0.4);
    poly(painter, vec![top, r, l], roof, edge);
    if w >= 9.0 {
        let door = Rect::from_min_size(base - Vec2::new(w * 0.09, h * 0.65), Vec2::new(w * 0.18, h * 0.65));
        painter.rect_filled(door, 0.0, INK);
        if lived {
            let window = Rect::from_min_size(body.left_top() + Vec2::new(w * 0.12, h * 0.25), Vec2::splat(w * 0.16));
            painter.rect_filled(window, 0.0, Color32::from_rgb(235, 180, 60));
        }
    }
    if !lived && w >= 9.0 {
        painter.circle_filled(top.lerp(r, 0.5) + Vec2::new(0.0, 1.0), w * 0.09, INK);
    }
}

#[derive(Clone, Copy)]
pub enum Craft {
    Mule,
    Cart,
    Boat,
    Train,
}

/// A trader's vehicle, `r` being half its width. The load shows its colour.
pub fn vehicle(painter: &Painter, craft: Craft, at: Pos2, r: f32, load: Option<Color32>) {
    let p = |x: f32, y: f32| at + Vec2::new(x, y) * r;
    let edge = Stroke::new((r * 0.1).clamp(0.5, 1.2), INK);
    match craft {
        Craft::Mule => {
            let hide = Color32::from_rgb(138, 104, 76);
            for x in [-0.55, -0.25, 0.25, 0.5] {
                painter.line_segment([p(x, 0.2), p(x, 0.8)], Stroke::new(r * 0.14, hide));
            }
            painter.rect(Rect::from_min_max(p(-0.7, -0.15), p(0.6, 0.35)), r * 0.25, hide, edge, egui::StrokeKind::Outside);
            poly(painter, vec![p(0.45, -0.1), p(0.75, -0.65), p(1.05, -0.35), p(0.7, 0.1)], hide, edge);
            painter.line_segment([p(0.75, -0.65), p(0.68, -0.98)], Stroke::new(r * 0.13, hide));
            if let Some(color) = load {
                painter.rect(Rect::from_min_max(p(-0.45, -0.6), p(0.25, -0.1)), r * 0.2, color, edge, egui::StrokeKind::Outside);
            }
        }
        Craft::Cart => {
            let wood = Color32::from_rgb(150, 110, 70);
            if let Some(color) = load {
                poly(painter, vec![p(-0.75, -0.15), p(-0.45, -0.75), p(0.3, -0.75), p(0.55, -0.15)], color, edge);
            }
            painter.rect(Rect::from_min_max(p(-0.85, -0.15), p(0.65, 0.3)), 1.0, wood, edge, egui::StrokeKind::Outside);
            painter.line_segment([p(0.65, 0.05), p(1.2, 0.05)], Stroke::new(r * 0.12, INK));
            for x in [-0.5, 0.3] {
                painter.circle(p(x, 0.5), r * 0.3, wood, edge);
                painter.circle_filled(p(x, 0.5), r * 0.07, INK);
            }
        }
        Craft::Train => {
            // A boiler, a cab, a chimney and wheels, with a wagon behind.
            let iron = Color32::from_rgb(48, 52, 60);
            painter.rect_filled(Rect::from_min_max(p(-0.1, -0.35), p(0.8, 0.2)), r * 0.2, iron);
            painter.rect_filled(Rect::from_min_max(p(-0.45, -0.7), p(-0.1, 0.2)), 1.0, iron);
            painter.rect_filled(Rect::from_min_max(p(0.45, -0.7), p(0.65, -0.35)), 0.0, iron);
            painter.rect_filled(Rect::from_min_max(p(-1.3, -0.2), p(-0.55, 0.2)), 1.0, load.unwrap_or(Color32::from_rgb(120, 90, 60)));
            for x in [-1.15, -0.75, -0.25, 0.25, 0.65] {
                painter.circle(p(x, 0.3), r * 0.16, iron, Stroke::new(0.6, Color32::WHITE));
            }
        }
        Craft::Boat => {
            poly(painter, vec![p(-1.1, 0.15), p(1.1, 0.15), p(0.7, 0.7), p(-0.7, 0.7)], Color32::from_rgb(112, 78, 52), edge);
            painter.line_segment([p(0.0, 0.15), p(0.0, -1.0)], Stroke::new(r * 0.1, INK));
            let sail = load.unwrap_or(Color32::from_rgb(240, 236, 224));
            poly(painter, vec![p(0.08, -0.95), p(0.85, -0.2), p(0.08, -0.05)], sail, edge);
            poly(painter, vec![p(-0.08, -0.75), p(-0.08, -0.05), p(-0.65, -0.1)], Color32::from_rgb(240, 236, 224), edge);
        }
    }
}

/// A walking figure `h` tall. `step` swings arms and legs; `seed` gives each
/// their own hair, skin, hat and cut of clothes.
pub fn person(painter: &Painter, feet: Pos2, h: f32, coat: Color32, step: f32, seed: usize) {
    let p = |x: f32, y: f32| feet + Vec2::new(x, y) * h;
    let skin = [(236, 200, 168), (214, 170, 132), (190, 140, 104), (240, 212, 184)][(jitter(seed, 81) * 4.0) as usize % 4];
    let skin = Color32::from_rgb(skin.0, skin.1, skin.2);
    let hair = [(60, 40, 24), (112, 74, 40), (176, 140, 82), (44, 36, 32), (150, 80, 44)][(jitter(seed, 82) * 5.0) as usize % 5];
    let hair = Color32::from_rgb(hair.0, hair.1, hair.2);
    let dress = jitter(seed, 83) < 0.45;
    let shade = Color32::from_rgb((f32::from(coat.r()) * 0.7) as u8, (f32::from(coat.g()) * 0.7) as u8, (f32::from(coat.b()) * 0.7) as u8);
    let line = |a: Pos2, b: Pos2, wide: f32, color: Color32| {
        painter.line_segment([a, b], Stroke::new((h * wide).max(0.8), color));
    };
    let swing = step * 0.11;
    painter.circle_filled(p(0.0, 0.0), h * 0.13, Color32::from_black_alpha(28));
    // Legs and shoes, the far one first.
    for (side, out) in [(1.0_f32, swing), (-1.0, -swing)] {
        let foot = p(0.055 * side + out, -0.02);
        line(p(0.05 * side, -0.42), foot, 0.085, Color32::from_rgb(78, 62, 50));
        line(foot, foot + Vec2::new(h * 0.07, 0.0), 0.06, INK);
    }
    // The far arm, behind the body.
    line(p(0.09, -0.69), p(0.15 - swing * 0.8, -0.43), 0.065, shade);
    let edge = Stroke::new((h * 0.012).clamp(0.3, 0.8), INK);
    if dress {
        poly(painter, vec![p(-0.09, -0.73), p(0.09, -0.73), p(0.17, -0.16), p(-0.17, -0.16)], coat, edge);
        poly(painter, vec![p(-0.05, -0.55), p(0.05, -0.55), p(0.09, -0.2), p(-0.09, -0.2)], Color32::from_rgb(232, 224, 204), Stroke::NONE);
    } else {
        poly(painter, vec![p(-0.12, -0.73), p(0.12, -0.73), p(0.095, -0.38), p(-0.095, -0.38)], coat, edge);
        line(p(-0.095, -0.45), p(0.095, -0.45), 0.035, Color32::from_rgb(90, 60, 36));
    }
    // The near arm and its hand.
    let hand = p(-0.15 + swing * 0.8, -0.43);
    line(p(-0.09, -0.69), hand, 0.07, mix_to_white(coat, 0.12));
    painter.circle_filled(hand, h * 0.033, skin);
    // Head, hair and sometimes a hat.
    line(p(0.0, -0.75), p(0.0, -0.72), 0.07, skin);
    let head = p(0.0, -0.84);
    painter.circle_filled(head + Vec2::new(-h * 0.012, -h * 0.012), h * 0.108, hair);
    painter.circle_filled(head + Vec2::new(h * 0.014, h * 0.012), h * 0.092, skin);
    if h >= 22.0 {
        painter.circle_filled(head + Vec2::new(h * 0.048, -h * 0.004), h * 0.014, INK);
    }
    match (jitter(seed, 84) * 5.0) as usize {
        // A straw hat.
        0 => {
            let straw = Color32::from_rgb(214, 180, 96);
            line(p(-0.16, -0.91), p(0.16, -0.91), 0.04, straw);
            poly(painter, vec![p(-0.08, -0.92), p(-0.06, -1.0), p(0.06, -1.0), p(0.08, -0.92)], straw, edge);
        }
        // A cap or hood.
        1 => poly(painter, vec![p(-0.12, -0.87), p(-0.06, -0.98), p(0.07, -0.97), p(0.12, -0.9)], shade, edge),
        _ => {}
    }
}

fn mix_to_white(c: Color32, t: f32) -> Color32 {
    let m = |x: u8| (f32::from(x) + (255.0 - f32::from(x)) * t) as u8;
    Color32::from_rgb(m(c.r()), m(c.g()), m(c.b()))
}

/// Puffs rising from a chimney.
pub fn smoke(painter: &Painter, from: Pos2, size: f32, time: f64, seed: usize) {
    for k in 0..4 {
        let t = ((time * 0.35) as f32 + k as f32 / 4.0 + jitter(seed, 3)).fract();
        let drift = Vec2::new((t * 5.0 + seed as f32).sin() * size * 0.25 + t * size * 0.5, -t * size * 2.2);
        let fade = ((1.0 - t) * 150.0) as u8;
        painter.circle_filled(from + drift, size * (0.18 + t * 0.35), Color32::from_rgba_unmultiplied(120, 120, 120, fade));
    }
}

pub fn flames(painter: &Painter, base: Pos2, size: f32, time: f64) {
    for k in 0..5 {
        let x = (k as f32 - 2.0) * size * 0.35;
        let lick = 0.7 + 0.3 * ((time * 9.0) as f32 + k as f32 * 2.1).sin();
        let b = base + Vec2::new(x, 0.0);
        let hot = if k % 2 == 0 { Color32::from_rgb(240, 120, 20) } else { Color32::from_rgb(250, 190, 40) };
        poly(painter, vec![b + Vec2::new(0.0, -size * lick), b + Vec2::new(size * 0.22, 0.0), b - Vec2::new(size * 0.22, 0.0)],
            hot, Stroke::NONE);
    }
}

/// A flag on a pole, for a lord.
pub fn flag(painter: &Painter, foot: Pos2, h: f32) {
    let top = foot - Vec2::new(0.0, h);
    painter.line_segment([foot, top], Stroke::new((h * 0.07).max(1.0), INK));
    poly(painter, vec![top, top + Vec2::new(h * 0.55, h * 0.18), top + Vec2::new(0.0, h * 0.36)],
        Color32::from_rgb(230, 180, 30), Stroke::new(0.8, INK));
}
