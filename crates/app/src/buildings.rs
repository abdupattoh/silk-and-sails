//! Buildings seen a little from above and to the right, with their roofs on or
//! lifted off to show what goes on inside.

use crate::art::{self, INK, jitter, poly};
use crate::plan::Plot;
use crate::{hex, icons};
use eframe::egui::{Color32, Painter, Pos2, Stroke, Vec2};
use sim_core::config::{Icon, Look, Style};

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t) as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// How the picture is to be drawn this frame.
pub struct Light {
    pub winter: f32,
    pub time: f64,
    /// Roofs lifted off.
    pub open: bool,
}

/// What a building is made of and how it stands.
#[derive(Clone, Copy)]
struct Shape {
    w: f32,
    d: f32,
    wall: Color32,
    roof: Color32,
    /// Wall and roof heights, as shares of the width.
    rise: f32,
    pitch: f32,
}

const WOOD: Color32 = Color32::from_rgb(150, 110, 70);
const STONE: Color32 = Color32::from_rgb(178, 172, 160);
const BRICK: Color32 = Color32::from_rgb(168, 92, 70);
const PLASTER: Color32 = Color32::from_rgb(238, 224, 196);
const TILE: Color32 = Color32::from_rgb(178, 76, 52);
const SLATE: Color32 = Color32::from_rgb(92, 98, 112);
const THATCH: Color32 = Color32::from_rgb(190, 156, 82);

fn edge(w: f32) -> Stroke {
    Stroke::new((w * 0.02).clamp(0.5, 1.2), INK)
}

/// A flat convex face with its edges. It is filled as bare triangles and the
/// edges drawn one by one: smoothing the outline of a face seen nearly edge-on
/// throws long spikes off its sharp corners.
fn face(p: &Painter, pts: Vec<Pos2>, fill: Color32, line: Stroke) {
    let mut mesh = eframe::egui::Mesh::default();
    for &at in &pts {
        mesh.colored_vertex(at, fill);
    }
    for i in 2..pts.len() as u32 {
        mesh.add_triangle(0, i - 1, i);
    }
    p.add(eframe::egui::Shape::mesh(mesh));
    for i in 0..pts.len() {
        p.line_segment([pts[i], pts[(i + 1) % pts.len()]], line);
    }
}

fn quad(p: &Painter, pts: [Pos2; 4], fill: Color32, w: f32) {
    face(p, pts.to_vec(), fill, edge(w));
}

/// Walls and a gabled roof. Returns the top of the right-hand end of the ridge.
fn shell(p: &Painter, at: Pos2, s: Shape, light: &Light) -> Pos2 {
    let off = Vec2::new(s.d * 0.42, -s.d * 0.45);
    let (h, rise) = (s.w * s.rise, s.w * s.pitch);
    let (fl, fr) = (at - Vec2::new(s.w / 2.0, 0.0), at + Vec2::new(s.w / 2.0, 0.0));
    let up = Vec2::new(0.0, -h);
    // A shadow on the ground.
    face(p, vec![fl, fr + Vec2::new(s.w * 0.12, 0.0), fr + off + Vec2::new(s.w * 0.12, 0.0), fl + off], Color32::from_black_alpha(35), Stroke::NONE);
    quad(p, [fr, fr + off, fr + off + up, fr + up], mix(s.wall, Color32::BLACK, 0.22), s.w);
    quad(p, [fl, fr, fr + up, fl + up], s.wall, s.w);
    let snowy = mix(s.roof, Color32::WHITE, light.winter * 0.9 - 0.2);
    let apex = at + up - Vec2::new(0.0, rise);
    let eave = s.w * 0.06;
    let (l, r) = (fl + up - Vec2::new(eave, -1.0), fr + up + Vec2::new(eave, 1.0));
    quad(p, [r, r + off, apex + off, apex], mix(snowy, Color32::BLACK, 0.18), s.w);
    quad(p, [l, apex, apex + off, l + off], snowy, s.w);
    // The gable end facing us.
    face(p, vec![fl + up, apex + Vec2::new(0.0, 1.5), fr + up], s.wall, edge(s.w));
    apex + off
}

fn door_and_windows(p: &Painter, at: Pos2, s: Shape, lived: bool) {
    if s.w < 12.0 {
        return;
    }
    let h = s.w * s.rise;
    let door = eframe::egui::Rect::from_min_size(at - Vec2::new(s.w * 0.08, h * 0.62), Vec2::new(s.w * 0.16, h * 0.62));
    p.rect_filled(door, 1.0, Color32::from_rgb(90, 60, 40));
    let glass = if lived { Color32::from_rgb(244, 196, 80) } else { Color32::from_gray(70) };
    for x in [-0.34, 0.2] {
        let pane = eframe::egui::Rect::from_min_size(at + Vec2::new(s.w * x, -h * 0.72), Vec2::splat(s.w * 0.14));
        p.rect(pane, 0.0, glass, edge(s.w), eframe::egui::StrokeKind::Inside);
    }
}

fn chimney(p: &Painter, top: Pos2, w: f32, tall: f32) -> Pos2 {
    let rect = eframe::egui::Rect::from_min_size(top - Vec2::new(w / 2.0, tall), Vec2::new(w, tall));
    p.rect(rect, 0.0, BRICK, edge(w * 4.0), eframe::egui::StrokeKind::Inside);
    rect.center_top()
}

/// The floor and back walls of a building with its roof off. The function
/// given back places a point of the floor, from front left to back right.
fn open_shell(p: &Painter, at: Pos2, s: Shape, floor: Color32) -> impl Fn(f32, f32) -> Pos2 {
    let w = s.w * 1.08;
    let off = Vec2::new(s.d * 0.4, -s.d * 0.72);
    let fl = at - Vec2::new(w / 2.0, 0.0);
    let fr = at + Vec2::new(w / 2.0, 0.0);
    let up = Vec2::new(0.0, -w * s.rise * 0.6);
    quad(p, [fl, fr, fr + off, fl + off], floor, s.w);
    quad(p, [fl + off, fr + off, fr + off + up, fl + off + up], mix(s.wall, Color32::BLACK, 0.12), s.w);
    quad(p, [fl, fl + off, fl + off + up, fl + up], mix(s.wall, Color32::BLACK, 0.25), s.w);
    let low = Vec2::new(0.0, -w * 0.06);
    quad(p, [fr, fr + off, fr + off + low, fr + low], s.wall, s.w);
    quad(p, [fl, fr, fr + low, fl + low], s.wall, s.w);
    move |u: f32, v: f32| fl + Vec2::new(u * w, 0.0) + off * v
}

fn barrel(p: &Painter, at: Pos2, r: f32) {
    p.circle(at - Vec2::new(0.0, r), r, WOOD, edge(r * 8.0));
    p.line_segment([at - Vec2::new(r, r), at + Vec2::new(r, -r)], Stroke::new(1.0, INK));
}

fn crate_box(p: &Painter, at: Pos2, r: f32, fill: Color32) {
    let rect = eframe::egui::Rect::from_min_max(at - Vec2::new(r, r * 2.0), at + Vec2::new(r, 0.0));
    p.rect(rect, 1.0, fill, edge(r * 8.0), eframe::egui::StrokeKind::Inside);
}

fn shed(p: &Painter, plot: &Plot, w: f32, wall: Color32, roof: Color32, light: &Light) -> Shape {
    let s = Shape { w, d: plot.d * w / plot.w, wall, roof, rise: 0.42, pitch: 0.3 };
    shell(p, plot.at - Vec2::new(plot.w * 0.5 - w * 0.55, plot.d * 0.35), s, light);
    s
}

/// A dwelling, in one of a few shapes.
pub fn house(p: &Painter, plot: &Plot, style: Style, lived: bool, smoking: bool, family: usize, light: &Light) {
    let pick = (jitter(plot.seed, 61) * 4.0) as usize;
    let (wall, roof, rise, pitch, wide) = match (style, pick) {
        // Cottage, tall gable, half-timbered and long house.
        (Style::Timber, 0) => (PLASTER, THATCH, 0.40, 0.42, 1.0),
        (Style::Timber, 1) => (Color32::from_rgb(214, 190, 160), TILE, 0.82, 0.44, 0.82),
        (Style::Timber, 2) => (PLASTER, mix(TILE, THATCH, 0.35), 0.62, 0.36, 0.95),
        (Style::Timber, _) => (STONE, SLATE, 0.42, 0.26, 1.18),
        // Terraces, villas and tall tenements in brick.
        (Style::Brick, 0) => (BRICK, SLATE, 0.62, 0.24, 1.15),
        (Style::Brick, 1) => (mix(BRICK, Color32::BLACK, 0.15), SLATE, 0.95, 0.2, 0.9),
        (Style::Brick, 2) => (Color32::from_rgb(214, 180, 130), SLATE, 0.6, 0.3, 1.0),
        (Style::Brick, _) => (mix(BRICK, PLASTER, 0.25), mix(TILE, SLATE, 0.3), 0.55, 0.34, 1.0),
    };
    let (wall, roof) = if lived { (wall, roof) } else { (Color32::from_gray(165), Color32::from_gray(112)) };
    let s = Shape { w: plot.w * wide, d: plot.d, wall, roof, rise, pitch };
    if light.open {
        let floor = if lived { Color32::from_rgb(206, 170, 122) } else { Color32::from_gray(140) };
        let on = open_shell(p, plot.at, s, floor);
        if lived {
            // A bed, a hearth and whoever lives here.
            quad(p, [on(0.55, 0.62), on(0.92, 0.62), on(0.92, 0.92), on(0.55, 0.92)], Color32::from_rgb(160, 60, 60), s.w);
            p.circle_filled(on(0.2, 0.78), s.w * 0.07, Color32::from_rgb(240, 130, 30));
            for k in 0..family {
                let u = 0.18 + 0.64 * jitter(plot.seed + k, 62);
                let v = 0.12 + 0.4 * jitter(plot.seed + k, 63);
                let coat = [Color32::from_rgb(70, 100, 140), Color32::from_rgb(140, 80, 60), Color32::from_rgb(90, 120, 70)][(plot.seed + k) % 3];
                art::person(p, on(u, v), s.w * if k > 1 { 0.36 } else { 0.52 }, coat, 0.2, plot.seed + k);
            }
        }
        return;
    }
    let top = shell(p, plot.at, s, light);
    if style == Style::Timber && pick == 2 && lived && s.w >= 14.0 {
        let h = s.w * s.rise;
        let beam = Stroke::new(s.w * 0.035, Color32::from_rgb(100, 66, 40));
        for x in [-0.5, -0.14, 0.14, 0.5] {
            p.line_segment([plot.at + Vec2::new(s.w * x, 0.0), plot.at + Vec2::new(s.w * x, -h)], beam);
        }
        p.line_segment([plot.at + Vec2::new(-s.w * 0.5, -h), plot.at + Vec2::new(-s.w * 0.14, 0.0)], beam);
        p.line_segment([plot.at + Vec2::new(s.w * 0.5, -h), plot.at + Vec2::new(s.w * 0.14, 0.0)], beam);
    }
    door_and_windows(p, plot.at, s, lived);
    if lived && (style == Style::Brick || pick % 2 == 0) {
        let mouth = chimney(p, top + Vec2::new(-s.w * 0.2, s.w * 0.12), s.w * 0.11, s.w * 0.24);
        if smoking {
            art::smoke(p, mouth, s.w * 0.28, light.time, plot.seed);
        }
    }
}

/// One building, or field, of a trade. `busy` is how hard it works, `hands`
/// the workers drawn inside, `upgrades` how far it has been improved.
#[allow(clippy::too_many_arguments)]
pub fn works(p: &Painter, plot: &Plot, look: Look, icon: Icon, good: &str, coat: &str, busy: f32, hands: usize, upgrades: usize, light: &Light) {
    let (at, w, d) = (plot.at, plot.w, plot.d);
    let colour = hex(good);
    let coat = hex(coat);
    let ground = |fill: Color32| {
        // An uneven patch of worked ground.
        let pts: Vec<Pos2> = [(-0.55, 0.0), (0.5, 0.04), (0.62, -0.45), (0.45, -0.98), (-0.3, -1.05), (-0.58, -0.6)]
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                let shake = (jitter(plot.seed + i, 64) - 0.5) * 0.12;
                at + Vec2::new((x + shake) * w, (y + shake) * d * 1.2)
            })
            .collect();
        face(p, pts, mix(fill, Color32::WHITE, light.winter * 0.6), Stroke::new(1.0, mix(fill, INK, 0.5)));
    };
    // Where the hands stand in the open.
    let outside = |k: usize| at + Vec2::new((jitter(plot.seed + k, 65) - 0.5) * w * 0.8, -jitter(plot.seed + k, 66) * d * 0.8);
    let workers_out = |from: usize| {
        for k in from..hands {
            let step = ((light.time * 4.0) as f32 + (plot.seed + k) as f32).sin() * busy;
            art::person(p, outside(k), w * 0.2, coat, step, plot.seed + k);
        }
    };
    let goods = |n: usize, place: &dyn Fn(usize) -> Pos2| {
        for i in 0..n {
            icons::draw(p, icon, place(i), w * 0.055, colour);
        }
    };
    let indoors = |s: Shape, floor: Color32, fittings: &dyn Fn(&dyn Fn(f32, f32) -> Pos2)| {
        let on = open_shell(p, at, s, floor);
        fittings(&on);
        for k in 0..hands {
            let u = 0.2 + 0.6 * jitter(plot.seed + k, 67);
            let v = 0.08 + 0.45 * jitter(plot.seed + k, 68);
            let step = ((light.time * 5.0) as f32 + k as f32).sin() * busy;
            art::person(p, on(u, v), s.w * 0.36, coat, step, plot.seed + k);
        }
        // What has been made, by the door.
        for i in 0..(busy * 3.0).round() as usize {
            icons::draw(p, icon, on(0.72 + 0.1 * i as f32, 0.12), s.w * 0.08, colour);
        }
    };
    let smoke_from = |mouth: Pos2, size: f32| {
        if busy > 0.1 {
            art::smoke(p, mouth, size * busy.max(0.4), light.time, plot.seed);
        }
    };

    match look {
        Look::Farm => {
            ground(if upgrades > 0 { Color32::from_rgb(214, 182, 84) } else { Color32::from_rgb(196, 172, 96) });
            for row in 0..6 {
                let y = -d * 0.12 - row as f32 * d * 0.17;
                p.line_segment([at + Vec2::new(-w * 0.42, y + d * 0.04), at + Vec2::new(w * 0.46, y - d * 0.04)], Stroke::new(1.5, Color32::from_rgb(150, 124, 60)));
            }
            let shown = (busy * 8.0).round() as usize;
            goods(shown, &|i| at + Vec2::new(-w * 0.2 + (i % 4) as f32 * w * 0.19, -d * 0.25 - (i / 4) as f32 * d * 0.4));
            let barn = Shape { w: w * 0.34, d: d * 0.45, wall: Color32::from_rgb(160, 84, 60), roof: THATCH, rise: 0.55, pitch: 0.4 };
            let spot = at + Vec2::new(-w * 0.34, -d * 0.62);
            if light.open {
                let on = open_shell(p, spot, barn, THATCH);
                goods(3, &|i| on(0.25 + 0.25 * i as f32, 0.6));
            } else {
                shell(p, spot, barn, light);
                door_and_windows(p, spot, barn, false);
            }
            workers_out(0);
        }
        Look::Pasture => {
            ground(Color32::from_rgb(150, 188, 110));
            let fence = Stroke::new(1.2, WOOD);
            let corners = [at + Vec2::new(-w * 0.45, -d * 0.1), at + Vec2::new(w * 0.42, -d * 0.08), at + Vec2::new(w * 0.46, -d * 0.95), at + Vec2::new(-w * 0.36, -d)];
            for i in 0..4 {
                p.line_segment([corners[i], corners[(i + 1) % 4]], fence);
            }
            for i in 0..3 + (busy * 6.0) as usize {
                let amble = ((light.time * 0.4) as f32 + i as f32 * 1.7).sin() * w * 0.02;
                let sheep = outside(i + 20) + Vec2::new(amble, 0.0);
                p.circle(sheep, w * 0.055, Color32::from_gray(245), edge(w * 0.6));
                p.circle_filled(sheep + Vec2::new(w * 0.055, -w * 0.01), w * 0.028, INK);
            }
            workers_out(0);
        }
        Look::Saltpan => {
            ground(Color32::from_rgb(186, 172, 140));
            for i in 0..6 {
                let c = at + Vec2::new(-w * 0.3 + (i % 3) as f32 * w * 0.3, -d * 0.28 - (i / 3) as f32 * d * 0.42);
                let pan = eframe::egui::Rect::from_center_size(c, Vec2::new(w * 0.25, d * 0.3));
                let full = if (i as f32) < busy * 6.0 { Color32::from_rgb(214, 232, 240) } else { Color32::from_rgb(150, 190, 205) };
                p.rect(pan, 2.0, full, edge(w), eframe::egui::StrokeKind::Inside);
            }
            goods((busy * 3.0) as usize, &|i| at + Vec2::new(w * 0.44, -d * 0.2 * i as f32 - 4.0));
            workers_out(0);
        }
        Look::Fishery => {
            ground(Color32::from_rgb(196, 184, 150));
            let hut = shed(p, plot, w * 0.52, Color32::from_rgb(150, 126, 100), THATCH, light);
            // Nets drying, and a boat drawn up.
            for i in 0..5 {
                let x = w * 0.08 + i as f32 * w * 0.09;
                p.line_segment([at + Vec2::new(x, -d * 0.7), at + Vec2::new(x + w * 0.04, -d * 0.25)], Stroke::new(0.8, INK));
                p.line_segment([at + Vec2::new(w * 0.06, -d * 0.3 - i as f32 * d * 0.1), at + Vec2::new(w * 0.5, -d * 0.3 - i as f32 * d * 0.1)], Stroke::new(0.8, INK));
            }
            art::vehicle(p, art::Craft::Sail, at + Vec2::new(w * 0.3, -2.0), hut.w * 0.22, None, false);
            goods((busy * 4.0) as usize, &|i| at + Vec2::new(-w * 0.35 + i as f32 * w * 0.12, -3.0));
            workers_out(1);
        }
        Look::Woodcutter | Look::Trapper => {
            ground(Color32::from_rgb(150, 150, 100));
            if light.open {
                let s = Shape { w: w * 0.6, d: d * 0.8, wall: WOOD, roof: THATCH, rise: 0.4, pitch: 0.34 };
                indoors(s, Color32::from_rgb(176, 140, 100), &|on| {
                    crate_box(p, on(0.2, 0.7), s.w * 0.08, WOOD);
                });
                return;
            }
            shed(p, plot, w * 0.55, WOOD, mix(THATCH, INK, 0.15), light);
            if look == Look::Woodcutter {
                for i in 0..3 + (busy * 4.0) as usize {
                    let c = at + Vec2::new(w * 0.14 + (i % 4) as f32 * w * 0.1 + (i / 4) as f32 * w * 0.05, -w * 0.06 - (i / 4) as f32 * w * 0.09);
                    p.circle(c, w * 0.052, Color32::from_rgb(206, 166, 110), Stroke::new(1.2, Color32::from_rgb(110, 76, 46)));
                }
                for i in 0..3 {
                    p.circle(outside(i + 30), w * 0.035, WOOD, edge(w));
                }
            } else {
                let rack = at + Vec2::new(w * 0.14, -d * 0.55);
                p.line_segment([rack, rack + Vec2::new(w * 0.34, 0.0)], Stroke::new(1.5, WOOD));
                goods(1 + (busy * 3.0) as usize, &|i| rack + Vec2::new(w * 0.05 + i as f32 * w * 0.09, w * 0.07));
            }
            workers_out(0);
        }
        Look::Mine => {
            ground(Color32::from_rgb(150, 140, 126));
            // A heap, the shaft's frame and its wheel, and the pit mouth.
            poly(p, vec![at + Vec2::new(w * 0.08, -2.0), at + Vec2::new(w * 0.32, -d * 0.75), at + Vec2::new(w * 0.56, -2.0)], mix(colour, STONE, 0.3), edge(w));
            poly(p, vec![at + Vec2::new(-w * 0.5, -2.0), at + Vec2::new(-w * 0.46, -d * 0.55), at + Vec2::new(-w * 0.26, -d * 0.7), at + Vec2::new(-w * 0.06, -2.0)], STONE, edge(w));
            p.circle_filled(at + Vec2::new(-w * 0.28, -d * 0.18), w * 0.09, INK);
            let top = at + Vec2::new(0.0, -w * 0.72);
            for x in [-0.14, 0.14] {
                p.line_segment([at + Vec2::new(w * x, -d * 0.2), top], Stroke::new(w * 0.035, WOOD));
            }
            let turn = if busy > 0.1 { light.time as f32 * 1.5 } else { 0.0 };
            p.circle_stroke(top, w * 0.1, Stroke::new(1.5, INK));
            for k in 0..3 {
                let a = turn + k as f32 * 1.047;
                let arm = Vec2::new(a.cos(), a.sin()) * w * 0.1;
                p.line_segment([top - arm, top + arm], Stroke::new(1.0, INK));
            }
            if upgrades > 1 {
                let mouth = chimney(p, at + Vec2::new(w * 0.44, -d * 0.6), w * 0.09, w * 0.4);
                smoke_from(mouth, w * 0.18);
            }
            goods((busy * 4.0) as usize, &|i| at + Vec2::new(-w * 0.02 + i as f32 * w * 0.12, -4.0));
            workers_out(0);
        }
        Look::Bakery | Look::Weaver | Look::Salter | Look::Furnace | Look::Smithy | Look::Workshop => {
            let (wall, roof, rise, pitch) = match look {
                Look::Bakery => (Color32::from_rgb(236, 208, 164), TILE, 0.52, 0.36),
                Look::Weaver => (Color32::from_rgb(208, 196, 214), mix(TILE, SLATE, 0.6), 0.44, 0.3),
                Look::Salter => (Color32::from_rgb(176, 196, 190), THATCH, 0.46, 0.34),
                Look::Furnace => (mix(BRICK, INK, 0.3), mix(SLATE, INK, 0.3), 0.6, 0.18),
                Look::Smithy => (STONE, SLATE, 0.5, 0.16),
                _ => (PLASTER, SLATE, 0.5, 0.3),
            };
            let s = Shape { w, d, wall, roof, rise, pitch };
            if light.open {
                indoors(s, Color32::from_rgb(196, 170, 136), &|on| match look {
                    Look::Bakery => {
                        let oven = on(0.22, 0.75);
                        p.circle(oven, w * 0.15, BRICK, edge(w));
                        p.circle_filled(oven + Vec2::new(0.0, w * 0.04), w * 0.06, Color32::from_rgb(250, 150, 40));
                        quad(p, [on(0.45, 0.62), on(0.92, 0.62), on(0.92, 0.82), on(0.45, 0.82)], WOOD, w);
                    }
                    Look::Weaver => {
                        for k in 0..3 {
                            let u = 0.1 + 0.3 * k as f32;
                            quad(p, [on(u, 0.6), on(u + 0.22, 0.6), on(u + 0.22, 0.92), on(u, 0.92)], WOOD, w);
                            for t in 1..4 {
                                let x = u + 0.055 * t as f32;
                                p.line_segment([on(x, 0.62), on(x, 0.9)], Stroke::new(1.0, colour));
                            }
                        }
                    }
                    Look::Salter => {
                        for k in 0..6 {
                            barrel(p, on(0.12 + 0.15 * k as f32, 0.85), w * 0.07);
                        }
                        quad(p, [on(0.2, 0.55), on(0.7, 0.55), on(0.7, 0.68), on(0.2, 0.68)], WOOD, w);
                    }
                    Look::Furnace => {
                        let fire = on(0.3, 0.78);
                        p.circle(fire, w * 0.19, mix(BRICK, INK, 0.2), edge(w));
                        let glow = if busy > 0.1 { Color32::from_rgb(255, 150, 30) } else { Color32::from_gray(60) };
                        p.circle_filled(fire + Vec2::new(0.0, w * 0.05), w * 0.09, glow);
                        for k in 0..3 {
                            crate_box(p, on(0.68 + 0.1 * k as f32, 0.7), w * 0.05, Color32::from_gray(90));
                        }
                    }
                    _ => {
                        let anvil = on(0.3, 0.6);
                        crate_box(p, anvil, w * 0.06, Color32::from_gray(60));
                        p.line_segment([anvil + Vec2::new(-w * 0.11, -w * 0.13), anvil + Vec2::new(w * 0.11, -w * 0.13)], Stroke::new(w * 0.05, Color32::from_gray(60)));
                        p.circle_filled(on(0.75, 0.78), w * 0.08, Color32::from_rgb(250, 130, 30));
                    }
                });
                return;
            }
            let top = shell(p, at, s, light);
            door_and_windows(p, at, s, true);
            match look {
                Look::Bakery => {
                    // The oven's dome against the side.
                    let oven = at + Vec2::new(w * 0.62, -w * 0.02);
                    p.circle(oven - Vec2::new(0.0, w * 0.1), w * 0.14, BRICK, edge(w));
                    let mouth = chimney(p, oven - Vec2::new(0.0, w * 0.2), w * 0.08, w * 0.18);
                    smoke_from(mouth, w * 0.2);
                    if upgrades > 0 {
                        // The water wheel.
                        let hub = at + Vec2::new(-w * 0.56, -w * 0.2);
                        let turn = light.time as f32 * busy;
                        p.circle_stroke(hub, w * 0.2, Stroke::new(w * 0.035, WOOD));
                        for k in 0..4 {
                            let a = turn + k as f32 * 0.785;
                            let arm = Vec2::new(a.cos(), a.sin()) * w * 0.22;
                            p.line_segment([hub - arm, hub + arm], Stroke::new(1.2, INK));
                        }
                    }
                }
                Look::Weaver => {
                    // Cloth hung out.
                    let from = at + Vec2::new(w * 0.56, -w * 0.38);
                    p.line_segment([from, from + Vec2::new(w * 0.34, 0.0)], Stroke::new(1.0, INK));
                    for k in 0..3 {
                        let c = eframe::egui::Rect::from_min_size(from + Vec2::new(w * 0.11 * k as f32, 0.0), Vec2::new(w * 0.09, w * 0.24));
                        p.rect(c, 1.0, mix(colour, Color32::WHITE, 0.25 * k as f32), edge(w), eframe::egui::StrokeKind::Inside);
                    }
                }
                Look::Salter => {
                    for k in 0..4 {
                        barrel(p, at + Vec2::new(w * 0.6 + (k % 2) as f32 * w * 0.13, -(k / 2) as f32 * w * 0.13), w * 0.07);
                    }
                }
                Look::Furnace => {
                    let mouth = chimney(p, top + Vec2::new(0.0, w * 0.1), w * 0.14, w * 0.85);
                    smoke_from(mouth, w * 0.32);
                    if busy > 0.1 {
                        let flicker = 0.8 + 0.2 * ((light.time * 7.0) as f32).sin();
                        p.circle_filled(at + Vec2::new(w * 0.27, -w * 0.16), w * 0.09 * flicker, Color32::from_rgb(255, 140, 30));
                    }
                }
                _ => {
                    let mouth = chimney(p, top + Vec2::new(-w * 0.1, w * 0.12), w * 0.11, w * 0.34);
                    smoke_from(mouth, w * 0.22);
                    crate_box(p, at + Vec2::new(w * 0.62, 0.0), w * 0.08, WOOD);
                }
            }
            // A sign of what is made here.
            icons::draw(p, icon, at + Vec2::new(-w * 0.64, -w * 0.12), w * 0.11, colour);
        }
    }
}

/// A warehouse, with what overflows stacked beside it.
pub fn store(p: &Painter, plot: &Plot, full: f32, light: &Light) {
    let (at, w) = (plot.at, plot.w);
    let s = Shape { w, d: plot.d, wall: Color32::from_rgb(206, 178, 138), roof: Color32::from_rgb(132, 78, 56), rise: 0.42, pitch: 0.28 };
    let boxes = (full * 15.0).round() as usize;
    if light.open {
        let on = open_shell(p, at, s, Color32::from_rgb(176, 146, 110));
        for i in (0..boxes).rev() {
            crate_box(p, on(0.12 + 0.19 * (i % 5) as f32, 0.12 + 0.33 * (i / 5) as f32), w * 0.065, Color32::from_rgb(170, 128, 76));
        }
        return;
    }
    shell(p, at, s, light);
    let door = eframe::egui::Rect::from_min_size(at - Vec2::new(w * 0.14, w * 0.3), Vec2::new(w * 0.28, w * 0.3));
    p.rect(door, 2.0, Color32::from_rgb(100, 66, 44), edge(w), eframe::egui::StrokeKind::Inside);
    for i in 0..boxes.min(6) {
        crate_box(p, at + Vec2::new(-w * 0.44 + (i % 3) as f32 * w * 0.11, 3.0 - (i / 3) as f32 * w * 0.1), w * 0.05, Color32::from_rgb(170, 128, 76));
    }
}

pub fn church(p: &Painter, plot: &Plot, style: Style, light: &Light) {
    let (at, w) = (plot.at, plot.w);
    let wall = if style == Style::Brick { mix(BRICK, PLASTER, 0.2) } else { STONE };
    let nave = Shape { w: w * 0.8, d: plot.d, wall, roof: SLATE, rise: 0.6, pitch: 0.42 };
    if light.open {
        let on = open_shell(p, at, nave, Color32::from_rgb(190, 180, 164));
        for k in 0..4 {
            let v = 0.15 + 0.17 * k as f32;
            p.line_segment([on(0.15, v), on(0.42, v)], Stroke::new(2.0, WOOD));
            p.line_segment([on(0.58, v), on(0.85, v)], Stroke::new(2.0, WOOD));
        }
        quad(p, [on(0.35, 0.82), on(0.65, 0.82), on(0.65, 0.94), on(0.35, 0.94)], PLASTER, w);
        return;
    }
    shell(p, at, nave, light);
    door_and_windows(p, at, nave, true);
    // The tower, with its spire.
    let foot = at + Vec2::new(-w * 0.46, 0.0);
    let tower = eframe::egui::Rect::from_min_max(foot - Vec2::new(w * 0.14, w * 1.05), foot + Vec2::new(w * 0.14, 0.0));
    p.rect(tower, 0.0, wall, edge(w), eframe::egui::StrokeKind::Inside);
    let tip = tower.center_top() - Vec2::new(0.0, w * 0.55);
    poly(p, vec![tip, tower.right_top() + Vec2::new(2.0, 0.0), tower.left_top() - Vec2::new(2.0, 0.0)], mix(SLATE, Color32::WHITE, light.winter * 0.7), edge(w));
    p.line_segment([tip, tip - Vec2::new(0.0, w * 0.14)], Stroke::new(1.2, INK));
    p.line_segment([tip + Vec2::new(-w * 0.05, -w * 0.09), tip + Vec2::new(w * 0.05, -w * 0.09)], Stroke::new(1.2, INK));
    p.circle_filled(tower.center_top() + Vec2::new(0.0, w * 0.18), w * 0.06, Color32::from_rgb(244, 196, 80));
}

pub fn hall(p: &Painter, plot: &Plot, light: &Light) {
    let (at, w) = (plot.at, plot.w);
    let s = Shape { w, d: plot.d, wall: Color32::from_rgb(230, 220, 200), roof: Color32::from_rgb(90, 70, 130), rise: 0.58, pitch: 0.28 };
    if light.open {
        let on = open_shell(p, at, s, Color32::from_rgb(150, 60, 70));
        quad(p, [on(0.2, 0.4), on(0.8, 0.4), on(0.8, 0.65), on(0.2, 0.65)], WOOD, w);
        art::person(p, on(0.5, 0.75), w * 0.34, Color32::from_rgb(230, 180, 30), 0.0, plot.seed);
        return;
    }
    shell(p, at, s, light);
    door_and_windows(p, at, s, true);
    for x in [-0.56, 0.56] {
        let t = eframe::egui::Rect::from_center_size(at + Vec2::new(w * x, -w * 0.42), Vec2::new(w * 0.2, w * 0.84));
        p.rect(t, 0.0, s.wall, edge(w), eframe::egui::StrokeKind::Inside);
        poly(p, vec![t.center_top() - Vec2::new(0.0, w * 0.3), t.right_top(), t.left_top()], s.roof, edge(w));
    }
    art::flag(p, at + Vec2::new(0.0, -w * 0.86), w * 0.45);
}

pub fn tree(p: &Painter, at: Pos2, size: f32, pine: bool, light: &Light) {
    let leaf = if pine {
        mix(Color32::from_rgb(66, 110, 66), Color32::WHITE, light.winter * 0.45)
    } else {
        mix(Color32::from_rgb(98, 142, 66), Color32::from_rgb(190, 180, 170), light.winter)
    };
    p.line_segment([at, at - Vec2::new(0.0, size * 0.7)], Stroke::new(size * 0.18, Color32::from_rgb(104, 76, 50)));
    if pine {
        for k in 0..2 {
            let base = at - Vec2::new(0.0, size * (0.45 + 0.55 * k as f32));
            poly(p, vec![base - Vec2::new(0.0, size * 1.05), base + Vec2::new(size * 0.6, 0.0), base - Vec2::new(size * 0.6, 0.0)], leaf, Stroke::NONE);
        }
    } else {
        p.circle_filled(at - Vec2::new(0.0, size * 1.1), size * 0.62, leaf);
        p.circle_filled(at - Vec2::new(size * 0.4, size * 0.8), size * 0.42, mix(leaf, Color32::BLACK, 0.08));
        p.circle_filled(at - Vec2::new(-size * 0.4, size * 0.85), size * 0.42, mix(leaf, Color32::WHITE, 0.1));
    }
}

const RAMPART: Color32 = Color32::from_rgb(170, 162, 148);

/// A length of town wall, crenellated.
pub fn wall(p: &Painter, a: Pos2, b: Pos2, unit: f32, light: &Light) {
    if (b.y - a.y).abs() > (b.x - a.x).abs() {
        // Running away from us, it shows its walk and one thin face.
        let (top, foot) = if a.y < b.y { (a, b) } else { (b, a) };
        let body = eframe::egui::Rect::from_min_max(top - Vec2::new(4.0, 15.0) * unit, foot + Vec2::new(4.0 * unit, -13.0 * unit));
        p.rect_filled(body.translate(Vec2::new(7.0, 14.0) * unit), 0.0, mix(RAMPART, Color32::BLACK, 0.25));
        p.rect(body, 0.0, mix(mix(RAMPART, Color32::WHITE, 0.2), Color32::WHITE, light.winter * 0.7), edge(14.0), eframe::egui::StrokeKind::Inside);
        return;
    }
    let up = Vec2::new(0.0, -15.0 * unit);
    let shade = RAMPART;
    p.line_segment([a + Vec2::new(4.0, 3.0) * unit, b + Vec2::new(4.0, 3.0) * unit], Stroke::new(8.0 * unit, Color32::from_black_alpha(35)));
    quad(p, [a, b, b + up, a + up], shade, 14.0);
    let top = mix(mix(shade, Color32::WHITE, 0.2), Color32::WHITE, light.winter * 0.7);
    p.line_segment([a + up, b + up], Stroke::new(6.0 * unit, top));
    for t in [0.2, 0.7] {
        let at = a.lerp(b, t) + up - Vec2::new(0.0, 2.0 * unit);
        p.rect_filled(eframe::egui::Rect::from_center_size(at, Vec2::splat(4.5 * unit)), 0.0, shade);
    }
}

pub fn tower(p: &Painter, at: Pos2, unit: f32, light: &Light) {
    let body = eframe::egui::Rect::from_min_max(at - Vec2::new(8.0, 30.0) * unit, at + Vec2::new(8.0, 0.0) * unit);
    p.rect(body, 1.0, RAMPART, edge(16.0), eframe::egui::StrokeKind::Inside);
    let roof = mix(TILE, Color32::WHITE, light.winter * 0.8 - 0.2);
    let tip = body.center_top() - Vec2::new(0.0, 15.0 * unit);
    poly(p, vec![tip, body.right_top() + Vec2::new(2.5 * unit, 0.0), body.left_top() - Vec2::new(2.5 * unit, 0.0)], roof, edge(16.0));
    p.rect_filled(eframe::egui::Rect::from_center_size(body.center() - Vec2::new(0.0, 4.0 * unit), Vec2::new(3.0, 7.0) * unit), 0.0, INK);
}
