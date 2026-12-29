//! Roads and railways between towns as they are drawn: at their true width,
//! carried over water on bridges, and the rails brought to a station.

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

/// The same line with a point every `step` along it.
fn evenly(line: &[Pos2], step: f32) -> Vec<Pos2> {
    let Some(&first) = line.first() else { return Vec::new() };
    let mut out = vec![first];
    let mut since = 0.0;
    for leg in line.windows(2) {
        let long = leg[0].distance(leg[1]);
        let mut at = step - since;
        while at <= long {
            out.push(leg[0] + (leg[1] - leg[0]) * (at / long));
            at += step;
        }
        since = (since + long) % step;
    }
    out.extend(line.last());
    out
}

/// Bridges under a way `wide` across, wherever it is over water. `iron` for a
/// railway's. Only what is in `view` is worked out.
pub fn bridges(painter: &Painter, line: &[Pos2], wide: f32, iron: bool, view: Rect, wet: impl Fn(Pos2) -> bool) {
    if wide < 1.0 || !view.expand(wide * 4.0).intersects(Rect::from_points(line)) {
        return;
    }
    let step = (wide * 0.6).max(3.0);
    let points = evenly(line, step);
    let over: Vec<bool> = points.iter().map(|&p| view.expand(step * 2.0).contains(p) && wet(p)).collect();
    let (deck, rim) = if iron { (Color32::from_rgb(120, 112, 104), Color32::from_rgb(58, 56, 60)) } else { (Color32::from_rgb(186, 172, 146), Color32::from_rgb(104, 92, 74)) };
    let mut at = 0;
    while at < points.len() {
        if !over[at] {
            at += 1;
            continue;
        }
        let from = at.saturating_sub(1);
        while at < points.len() && over[at] {
            at += 1;
        }
        let span: Vec<Pos2> = points[from..(at + 1).min(points.len())].to_vec();
        if span.len() < 2 {
            continue;
        }
        // Piers standing out to either side, then the deck and its parapets.
        for (k, pair) in span.windows(2).enumerate() {
            if k % 4 == 2 {
                let across = (pair[1] - pair[0]).normalized().rot90() * wide * 1.15;
                painter.line_segment([pair[0] - across, pair[0] + across], Stroke::new((wide * 0.45).max(1.5), rim));
            }
        }
        painter.add(Shape::line(span.clone(), Stroke::new(wide * 1.6, rim)));
        painter.add(Shape::line(span, Stroke::new(wide * 1.25, deck)));
    }
}

/// The width of a single line and its ballast, in metres.
pub const RAIL_METRES: f32 = 8.0;

/// A railway `wide` points across, `alpha` 0 to 1.
pub fn railway(painter: &Painter, line: &[Pos2], wide: f32, alpha: f32, view: Rect) {
    if !view.expand(wide * 2.0).intersects(Rect::from_points(line)) {
        return;
    }
    let shade = |r: u8, g: u8, b: u8| Color32::from_rgba_unmultiplied(r, g, b, (alpha * 235.0) as u8);
    // From high up only a dark line.
    if wide < 5.0 {
        painter.add(Shape::line(line.to_vec(), Stroke::new(wide.max(1.2), shade(56, 54, 58))));
        return;
    }
    painter.add(Shape::line(line.to_vec(), Stroke::new(wide, shade(150, 136, 118))));
    let points = evenly(line, (wide * 0.45).max(4.0));
    for pair in points.windows(2).filter(|p| view.contains(p[0])) {
        let across = (pair[1] - pair[0]).normalized().rot90() * wide * 0.4;
        painter.line_segment([pair[0] - across, pair[0] + across], Stroke::new((wide * 0.14).max(1.0), shade(94, 70, 50)));
    }
    for side in [-0.2, 0.2] {
        let rail: Vec<Pos2> = (0..line.len())
            .map(|i| {
                let way = line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)];
                line[i] + way.normalized().rot90() * wide * side
            })
            .collect();
        painter.add(Shape::line(rail, Stroke::new((wide * 0.08).max(0.8), shade(70, 68, 74))));
    }
}

/// Cuts a line short of its far end: nothing within `reach` of `town` is kept,
/// and it runs to `halt` instead.
pub fn end_at(line: &mut Vec<Pos2>, town: Pos2, reach: f32, halt: Pos2) {
    while line.len() > 1 && line.last().is_some_and(|p| p.distance(town) < reach) {
        line.pop();
    }
    line.push(halt);
}

/// A station house with its platform, beside the end of a line running `way`.
pub fn halt(painter: &Painter, at: Pos2, way: Vec2, wide: f32) {
    let along = if way.length_sq() > 0.0 { way.normalized() } else { Vec2::new(1.0, 0.0) };
    let aside = along.rot90();
    let block = |from: f32, to: f32, near: f32, far: f32, fill: Color32| {
        let corner = |a: f32, s: f32| at + along * a * wide + aside * s * wide;
        painter.add(Shape::convex_polygon(vec![corner(from, near), corner(to, near), corner(to, far), corner(from, far)], fill, Stroke::new(1.0, Color32::from_rgb(50, 36, 26))));
    };
    block(-6.0, 0.5, 0.6, 1.5, Color32::from_rgb(196, 184, 160));
    block(-4.5, -1.0, 1.5, 3.4, Color32::from_rgb(160, 72, 52));
    block(-4.5, -1.0, 2.2, 2.7, Color32::from_rgb(92, 98, 112));
}
