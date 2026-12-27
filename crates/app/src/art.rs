//! Drawings for the map and the town scene. All plain shapes, so no image
//! files are needed.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

pub const INK: Color32 = Color32::from_rgb(55, 40, 30);

pub fn poly(painter: &Painter, points: Vec<Pos2>, fill: Color32, edge: Stroke) {
    painter.add(Shape::convex_polygon(points, fill, edge));
}

/// A number from 0 to 1 that is the same every time for the same seed.
pub fn jitter(seed: usize, salt: u32) -> f32 {
    let x = (seed as u32).wrapping_mul(2_654_435_761).wrapping_add(salt.wrapping_mul(40_503));
    ((x ^ (x >> 15)).wrapping_mul(2_246_822_519) >> 8) as f32 / 16_777_216.0
}

/// Glints on the water of a tile, drifting.
pub fn waves(painter: &Painter, rect: Rect, seed: usize, time: f64) {
    if jitter(seed, 1) > 0.3 {
        return;
    }
    let s = rect.width();
    let drift = ((time * 0.9) as f32 + seed as f32).sin() * 0.12;
    let at = |x: f32, y: f32| rect.min + Vec2::new(x + drift, y) * s;
    let (x, y) = (0.15 + jitter(seed, 2) * 0.4, 0.3 + jitter(seed, 3) * 0.4);
    let wave = [at(x, y), at(x + 0.1, y - 0.05), at(x + 0.2, y), at(x + 0.3, y - 0.05)];
    painter.add(Shape::line(wave.to_vec(), Stroke::new(s * 0.025, Color32::from_white_alpha(80))));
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

pub use sim_core::config::Craft;

/// A trader's vehicle, `r` being half its length, heading west or east. The
/// load shows its colour.
pub fn vehicle(painter: &Painter, craft: Craft, at: Pos2, r: f32, load: Option<Color32>, west: bool) {
    let way = if west { -1.0 } else { 1.0 };
    let p = |x: f32, y: f32| at + Vec2::new(x * way, y) * r;
    let block = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_two_pos(p(x0, y0), p(x1, y1));
    let edge = Stroke::new((r * 0.07).clamp(0.4, 1.2), INK);
    let line = |a: (f32, f32), b: (f32, f32), wide: f32, color: Color32| {
        painter.line_segment([p(a.0, a.1), p(b.0, b.1)], Stroke::new((r * wide).max(0.5), color));
    };
    let shape = |points: &[(f32, f32)], fill: Color32| {
        poly(painter, points.iter().map(|&(x, y)| p(x, y)).collect(), fill, edge);
    };
    let wood = Color32::from_rgb(150, 110, 70);
    let canvas = Color32::from_rgb(242, 236, 218);
    // Foam along the waterline and a wake behind.
    let water = |stern: f32, bow: f32, low: f32| {
        let foam = Color32::from_white_alpha(170);
        line((stern, low), (bow, low), 0.07, foam);
        for k in 1..4 {
            let back = k as f32 * 0.32;
            let fade = Color32::from_white_alpha(150 - k * 38);
            line((stern - back, low - 0.02 - k as f32 * 0.04), (stern - back + 0.22, low - 0.02), 0.06, fade);
            line((stern - back, low + 0.04 + k as f32 * 0.05), (stern - back + 0.22, low + 0.04), 0.06, fade);
        }
    };
    match craft {
        Craft::Mule => {
            let hide = Color32::from_rgb(138, 104, 76);
            for x in [-0.55, -0.25, 0.25, 0.5] {
                line((x, 0.2), (x, 0.8), 0.14, hide);
            }
            painter.rect(block(-0.7, -0.15, 0.6, 0.35), r * 0.25, hide, edge, egui::StrokeKind::Outside);
            shape(&[(0.45, -0.1), (0.75, -0.65), (1.05, -0.35), (0.7, 0.1)], hide);
            line((0.75, -0.65), (0.68, -0.98), 0.13, hide);
            if let Some(color) = load {
                painter.rect(block(-0.45, -0.6, 0.25, -0.1), r * 0.2, color, edge, egui::StrokeKind::Outside);
            }
        }
        Craft::Cart => {
            // The wagon behind, and the horse in the shafts.
            let hide = Color32::from_rgb(112, 76, 52);
            for x in [0.62, 0.74, 1.0, 1.12] {
                line((x, 0.25), (x, 0.72), 0.09, hide);
            }
            painter.rect(block(0.55, 0.0, 1.18, 0.36), r * 0.16, hide, edge, egui::StrokeKind::Outside);
            shape(&[(1.05, 0.08), (1.2, -0.34), (1.45, -0.14), (1.22, 0.2)], hide);
            line((0.1, 0.18), (0.75, 0.2), 0.07, INK);
            if let Some(color) = load {
                shape(&[(-0.95, -0.12), (-0.8, -0.55), (-0.45, -0.72), (0.05, -0.55), (0.2, -0.12)], color);
                line((-0.62, -0.12), (-0.5, -0.66), 0.05, INK);
            }
            painter.rect(block(-1.05, -0.14, 0.3, 0.26), 1.0, wood, edge, egui::StrokeKind::Outside);
            for x in [-0.72, -0.04] {
                painter.circle(p(x, 0.45), r * 0.28, wood, edge);
                line((x - 0.2, 0.45), (x + 0.2, 0.45), 0.05, INK);
                line((x, 0.25), (x, 0.65), 0.05, INK);
            }
        }
        Craft::Train => {
            // A boiler, a cab, a chimney and wheels, with a wagon behind.
            let iron = Color32::from_rgb(48, 52, 60);
            painter.rect_filled(block(-0.1, -0.35, 0.8, 0.2), r * 0.2, iron);
            painter.rect_filled(block(-0.45, -0.7, -0.1, 0.2), 1.0, iron);
            painter.rect_filled(block(0.45, -0.7, 0.65, -0.35), 0.0, iron);
            painter.rect_filled(block(-1.3, -0.2, -0.55, 0.2), 1.0, load.unwrap_or(Color32::from_rgb(120, 90, 60)));
            for x in [-1.15, -0.75, -0.25, 0.25, 0.65] {
                painter.circle(p(x, 0.3), r * 0.16, iron, Stroke::new(0.6, Color32::WHITE));
            }
        }
        Craft::Barge => {
            water(-1.2, 1.1, 0.46);
            shape(&[(-1.2, 0.08), (1.25, 0.02), (0.95, 0.45), (-1.0, 0.45)], Color32::from_rgb(112, 78, 52));
            line((-1.14, 0.2), (1.12, 0.15), 0.05, Color32::from_rgb(160, 120, 80));
            if let Some(color) = load {
                for (x, y) in [(-0.55, 0.0), (-0.1, 0.0), (0.35, 0.0), (-0.33, -0.3), (0.12, -0.3)] {
                    painter.rect(block(x, y - 0.3, x + 0.4, y + 0.04), r * 0.08, color, edge, egui::StrokeKind::Inside);
                }
            }
            // A bargee and their pole.
            line((-0.9, 0.05), (-0.9, -0.38), 0.14, Color32::from_rgb(70, 96, 130));
            painter.circle_filled(p(-0.9, -0.5), r * 0.11, Color32::from_rgb(220, 180, 140));
            line((-0.75, -0.6), (-1.15, 0.6), 0.05, INK);
        }
        Craft::Sail => {
            water(-1.15, 1.0, 0.64);
            // A round-bellied hull with a castle at each end.
            let hull = Color32::from_rgb(106, 70, 44);
            shape(&[(-1.15, -0.05), (-0.55, 0.14), (0.6, 0.14), (1.2, -0.12), (0.9, 0.44), (0.55, 0.64), (-0.75, 0.64), (-1.05, 0.36)], hull);
            shape(&[(-1.2, -0.38), (-0.62, -0.3), (-0.58, 0.12), (-1.12, -0.04)], wood);
            shape(&[(0.72, -0.14), (1.22, -0.3), (1.16, -0.08), (0.76, 0.08)], wood);
            for y in [0.28, 0.46] {
                line((-0.98, y), (0.92, y), 0.035, Color32::from_rgb(160, 118, 76));
            }
            // Mast, rigging and one great square sail full of wind.
            line((0.0, 0.14), (0.0, -1.62), 0.075, INK);
            if r >= 7.0 {
                line((0.0, -1.55), (1.18, -0.2), 0.02, INK);
                line((0.0, -1.55), (-1.12, -0.36), 0.02, INK);
                line((1.15, -0.14), (1.55, -0.42), 0.055, INK);
                painter.rect_filled(block(-0.14, -1.5, 0.14, -1.38), 0.0, hull);
            }
            line((-0.72, -1.32), (0.72, -1.32), 0.07, INK);
            shape(&[(-0.66, -1.3), (0.66, -1.3), (0.82, -0.9), (0.84, -0.55), (0.66, -0.2), (-0.62, -0.26), (-0.5, -0.56), (-0.52, -0.95)], canvas);
            let stripe = load.unwrap_or(Color32::from_rgb(170, 60, 50));
            for x in [-0.3, 0.2] {
                shape(&[(x, -1.29), (x + 0.2, -1.29), (x + 0.34, -0.86), (x + 0.34, -0.55), (x + 0.2, -0.23), (x, -0.24), (x + 0.12, -0.56), (x + 0.13, -0.88)], stripe);
            }
            shape(&[(0.0, -1.62), (-0.55, -1.54), (-0.4, -1.47), (0.0, -1.48)], Color32::from_rgb(190, 40, 40));
        }
        Craft::Steam => {
            water(-1.25, 1.2, 0.62);
            let iron = Color32::from_rgb(40, 42, 50);
            shape(&[(-1.3, 0.05), (1.38, -0.02), (1.02, 0.62), (-1.05, 0.62)], iron);
            line((-1.12, 0.48), (1.1, 0.48), 0.13, Color32::from_rgb(160, 58, 44));
            line((-1.24, 0.11), (1.3, 0.05), 0.04, canvas);
            if let Some(color) = load {
                for x in [-1.0, 0.66, 0.96] {
                    painter.rect(block(x, -0.26, x + 0.26, 0.02), 1.0, color, edge, egui::StrokeKind::Inside);
                }
            }
            painter.rect(block(-0.6, -0.34, 0.52, 0.04), 1.0, canvas, edge, egui::StrokeKind::Outside);
            for k in 0..5 {
                painter.circle_filled(p(-0.46 + 0.22 * k as f32, -0.15), r * 0.05, iron);
            }
            // Funnel and smoke.
            shape(&[(-0.14, -0.34), (-0.2, -1.05), (0.1, -1.05), (0.14, -0.34)], Color32::from_rgb(176, 60, 44));
            line((-0.2, -1.0), (0.1, -1.0), 0.13, iron);
            for k in 0..4 {
                let t = k as f32;
                painter.circle_filled(p(-0.16 - 0.3 * t, -1.26 - 0.09 * t), r * (0.13 + 0.05 * t), Color32::from_rgba_unmultiplied(90, 90, 96, 150 - 30 * k));
            }
            if r >= 7.0 {
                for x in [-0.86, 0.82] {
                    line((x, 0.02), (x, -1.2), 0.045, INK);
                    line((x, -1.15), (x + 0.3, -0.02), 0.015, INK);
                }
            }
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

/// A town seen close on the map: streets, houses in rows about a church, and a
/// wall when it is great. `ring` shows how it fares.
#[allow(clippy::too_many_arguments)]
pub fn town(painter: &Painter, at: Pos2, radius: f32, houses: usize, lived: usize, walled: bool, ring: Color32, picked: Option<Color32>, time: f64, seed: usize) {
    let squash = |x: f32, y: f32| at + Vec2::new(x, y * 0.82) * radius;
    let round: Vec<Pos2> = (0..28)
        .map(|k| {
            let a = k as f32 / 28.0 * std::f32::consts::TAU;
            squash(a.cos(), a.sin())
        })
        .collect();
    if let Some(color) = picked {
        painter.add(Shape::closed_line(round.clone(), Stroke::new(8.0, color)));
    }
    poly(painter, round.clone(), Color32::from_rgb(190, 170, 132), Stroke::new(3.0, ring));
    let street = Stroke::new(radius * 0.11, Color32::from_rgb(214, 198, 164));
    painter.line_segment([squash(-1.0, 0.04), squash(1.0, 0.04)], street);
    painter.line_segment([squash(0.0, -0.98), squash(0.0, 0.98)], street);
    // Places for houses in rows, filled from the middle outwards.
    let cell = (radius * 1.55 / (houses as f32 + 5.0).sqrt()).min(radius * 0.42);
    let mut spots = Vec::new();
    let reach = (radius / cell) as i32 + 1;
    for row in -reach..=reach {
        for col in -reach..=reach {
            let p = Vec2::new((col as f32 + 0.5) * cell, (row as f32 + 0.5) * cell * 0.95);
            // The middle is left to the church and its yard.
            if p.length() < radius - cell * 0.5 && p.length() > cell * 1.1 {
                spots.push(p);
            }
        }
    }
    spots.sort_by(|a, b| a.length().total_cmp(&b.length()));
    spots.truncate(houses);
    let mut homes: Vec<(usize, Vec2)> = spots.into_iter().enumerate().collect();
    homes.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
    let church = |painter: &Painter| {
        let w = cell * 1.3;
        let base = at + Vec2::new(0.0, w * 0.25);
        house(painter, base, w, Color32::from_rgb(92, 98, 112), true);
        let tower = Rect::from_min_max(base + Vec2::new(-w * 0.72, -w * 1.25), base + Vec2::new(-w * 0.4, 0.0));
        painter.rect(tower, 0.0, Color32::from_rgb(214, 206, 190), Stroke::new(0.8, INK), egui::StrokeKind::Inside);
        let tip = tower.center_top() - Vec2::new(0.0, w * 0.6);
        poly(painter, vec![tip, tower.right_top(), tower.left_top()], Color32::from_rgb(92, 98, 112), Stroke::new(0.8, INK));
    };
    let mut drawn_church = false;
    for &(k, p) in &homes {
        if !drawn_church && p.y > 0.0 {
            church(painter);
            drawn_church = true;
        }
        let base = at + Vec2::new(p.x, p.y * 0.86 + cell * 0.35);
        let roof = [Color32::from_rgb(176, 82, 56), Color32::from_rgb(160, 70, 50), Color32::from_rgb(190, 152, 84)];
        house(painter, base, cell * 0.82, roof[(jitter(seed + k, 95) * 3.0) as usize % 3], k < lived);
        if k % 11 == 0 && k < lived {
            smoke(painter, base - Vec2::new(0.0, cell * 0.7), cell * 0.25, time, k + seed);
        }
    }
    if !drawn_church {
        church(painter);
    }
    if walled {
        let stone = Color32::from_rgb(168, 160, 146);
        painter.add(Shape::closed_line(round.clone(), Stroke::new(radius * 0.07, stone)));
        for p in round.iter().step_by(4) {
            painter.circle(*p, radius * 0.075, stone, Stroke::new(0.8, INK));
            painter.circle_filled(*p, radius * 0.045, Color32::from_rgb(160, 70, 50));
        }
    }
}
