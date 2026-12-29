//! Pictures rendered from our own models by tools/art/render.py, and the
//! ground textures laid under them.

use crate::sheets::{SHEETS, SPRITES};
use eframe::egui::{self, Color32, Mesh, Painter, Pos2, Rect, Shape, TextureHandle, TextureOptions, Vec2, epaint::Vertex};
use sim_core::config::Craft;
use std::collections::HashMap;

/// How much the camera flattens the ground: the sine of its height.
pub const SQUASH: f32 = 0.643;

#[derive(Clone, Copy)]
struct Sprite {
    sheet: usize,
    /// Place in the sheet, in points of the picture.
    at: Rect,
    /// Where the model's own origin on the ground falls, within `at`.
    anchor: Vec2,
    /// Points of the picture to one unit of the model.
    fine: f32,
    /// The snow that lies on it: sheet, place and anchor.
    snow: Option<(usize, Rect, Vec2)>,
}

#[derive(Clone, Copy)]
pub enum Ground {
    Grass,
    #[allow(dead_code)]
    Meadow,
    Cobble,
    Earth,
    Sand,
    Water,
    Snow,
}

pub struct Sprites {
    sheets: Vec<TextureHandle>,
    ground: Vec<TextureHandle>,
    found: HashMap<(&'static str, u8), Sprite>,
    /// How deep the snow lies where things are now being drawn, from 0 to 1.
    pub snow: std::cell::Cell<f32>,
    /// Pictures the current asset set draws in place of others.
    pub swap: std::cell::Cell<&'static [(String, String)]>,
    /// The time of day where things are being drawn: morning, noon, evening or
    /// night, from 0.
    pub hour: std::cell::Cell<u8>,
    /// How each vehicle lay when last drawn, so that it can be brought round.
    helm: std::cell::RefCell<HashMap<(u8, usize), Helm>>,
}

/// A vehicle's heading over the ground, with where and when it was drawn.
#[derive(Clone, Copy)]
struct Helm {
    angle: f32,
    at: Pos2,
    time: f64,
}

/// A heading brought from `was` towards `want` the short way, by no more than
/// `most`.
fn come_round(was: f32, want: f32, most: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let mut round = (want - was + PI).rem_euclid(TAU) - PI;
    // Right about: the same way every time, or it dithers between the two.
    if round.abs() > PI - 0.3 {
        round = round.abs();
    }
    was + round.clamp(-most, most)
}

/// How long a craft's picture is, in units of the model.
pub fn length(craft: Craft) -> f32 {
    match craft {
        Craft::Mule => 0.75,
        Craft::Cart => 1.35,
        Craft::Barge | Craft::SteamBarge => 1.85,
        Craft::Train => 1.6,
        Craft::Sail => 2.0,
        Craft::Ship | Craft::Steam => 2.9,
    }
}

/// Reads one of our own pictures, packed into the program.
fn picture(bytes: &[u8]) -> egui::ColorImage {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().expect("bundled pictures are sound");
    let mut data = vec![0; reader.output_buffer_size().expect("bundled pictures fit in memory")];
    let frame = reader.next_frame(&mut data).expect("bundled pictures are sound");
    let size = [frame.width as usize, frame.height as usize];
    let data = &data[..frame.buffer_size()];
    match frame.color_type {
        png::ColorType::Rgba => egui::ColorImage::from_rgba_unmultiplied(size, data),
        _ => egui::ColorImage::from_rgb(size, data),
    }
}

impl Sprites {
    pub fn load(ctx: &egui::Context) -> Sprites {
        let smooth = TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..TextureOptions::LINEAR };
        let sheets = SHEETS.iter().enumerate().map(|(i, b)| ctx.load_texture(format!("sheet{i}"), picture(b), smooth)).collect();
        let repeat = TextureOptions { wrap_mode: egui::TextureWrapMode::Repeat, ..smooth };
        let ground = [
            include_bytes!("../art/ground_grass.png").as_slice(),
            include_bytes!("../art/ground_meadow.png"),
            include_bytes!("../art/ground_cobble.png"),
            include_bytes!("../art/ground_earth.png"),
            include_bytes!("../art/ground_sand.png"),
            include_bytes!("../art/ground_water.png"),
            include_bytes!("../art/ground_snow.png"),
        ]
        .iter()
        .enumerate()
        .map(|(i, b)| ctx.load_texture(format!("ground{i}"), picture(b), repeat))
        .collect();
        let mut found: HashMap<(&'static str, u8), Sprite> = SPRITES
            .iter()
            .map(|&(name, k, sheet, x, y, w, h, ax, ay, fine)| {
                let at = Rect::from_min_size(Pos2::new(f32::from(x), f32::from(y)), Vec2::new(f32::from(w), f32::from(h)));
                ((name, k), Sprite { sheet: usize::from(sheet), at, anchor: Vec2::new(ax, ay), fine, snow: None })
            })
            .collect();
        for &(name, k, ..) in SPRITES {
            let Some(under) = name.strip_suffix("_snow") else { continue };
            let lies = found[&(name, k)];
            if let Some(thing) = found.get_mut(&(under, k)) {
                thing.snow = Some((lies.sheet, lies.at, lies.anchor));
            }
        }
        Sprites { sheets, ground, found, snow: Default::default(), swap: Default::default(), hour: Default::default(), helm: Default::default() }
    }

    /// The part of the screen a thing's picture covers.
    pub fn bounds(&self, name: &str, heading: u8, at: Pos2, unit: f32) -> Option<Rect> {
        let name = self.swap.get().iter().find(|s| s.0 == name).map_or(name, |s| s.1.as_str());
        let s = self.found.get(&(name, heading)).or_else(|| self.found.get(&(name, 0)))?;
        let scale = unit / s.fine;
        Some(Rect::from_min_size(at - s.anchor * scale, s.at.size() * scale))
    }

    /// Draws a thing standing at `at`, `unit` points to a unit of its model,
    /// leaning by `roll` radians.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, painter: &Painter, name: &str, heading: u8, at: Pos2, unit: f32, roll: f32, tint: Color32) {
        let name = self.swap.get().iter().find(|s| s.0 == name).map_or(name, |s| s.1.as_str());
        let Some(s) = self.found.get(&(name, heading)).or_else(|| self.found.get(&(name, 0))) else { return };
        let scale = unit / s.fine;
        let turn = egui::emath::Rot2::from_angle(roll);
        let put = |sheet: usize, part: Rect, anchor: Vec2, tint: Color32| {
            let texture = &self.sheets[sheet];
            let whole = texture.resolution_vec2();
            let mut mesh = Mesh::with_texture(texture.id());
            for (cx, cy) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                let within = Vec2::new(cx * part.width(), cy * part.height());
                let pos = at + turn * ((within - anchor) * scale);
                let uv = Pos2::new((part.min.x + within.x) / whole.x, (part.min.y + within.y) / whole.y);
                mesh.vertices.push(Vertex { pos, uv, color: tint });
            }
            mesh.indices = vec![0, 1, 2, 0, 2, 3];
            painter.add(Shape::mesh(mesh));
        };
        put(s.sheet, s.at, s.anchor, tint);
        let deep = self.snow.get();
        if deep > 0.0 {
            if let Some((sheet, part, anchor)) = s.snow {
                put(sheet, part, anchor, Color32::from_white_alpha((deep * 245.0) as u8));
            }
        }
    }

    /// A convex shape covered in a ground texture that stays put under it:
    /// `origin` is a fixed point of the ground and `size` the points one
    /// repeat of the texture covers.
    pub fn cover(&self, painter: &Painter, kind: Ground, points: &[Pos2], origin: Pos2, size: f32, tint: Color32) {
        let mut mesh = Mesh::with_texture(self.ground[kind as usize].id());
        for &pos in points {
            let uv = ((pos - origin) / size).to_pos2();
            mesh.vertices.push(Vertex { pos, uv, color: tint });
        }
        for i in 2..points.len() as u32 {
            mesh.indices.extend([0, i - 1, i]);
        }
        painter.add(Shape::mesh(mesh));
    }

    /// A strip of ground between two edges of as many points each.
    #[allow(clippy::too_many_arguments)]
    /// A way along a line, `wide` points across, fading out over `soft` at
    /// either side.
    #[allow(clippy::too_many_arguments)]
    pub fn way(&self, painter: &Painter, kind: Ground, line: &[Pos2], wide: f32, soft: f32, origin: Pos2, size: f32, tint: Color32) {
        if line.len() < 2 {
            return;
        }
        let mut mesh = Mesh::with_texture(self.ground[kind as usize].id());
        let clear = Color32::TRANSPARENT;
        for i in 0..line.len() {
            let along = line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)];
            let across = along.normalized().rot90();
            for (off, color) in [(-wide / 2.0 - soft, clear), (-wide / 2.0, tint), (wide / 2.0, tint), (wide / 2.0 + soft, clear)] {
                let pos = line[i] + across * off;
                mesh.vertices.push(Vertex { pos, uv: ((pos - origin) / size).to_pos2(), color });
            }
        }
        for i in 0..line.len() as u32 - 1 {
            for k in 0..3 {
                let a = i * 4 + k;
                mesh.indices.extend([a, a + 1, a + 5, a, a + 5, a + 4]);
            }
        }
        painter.add(Shape::mesh(mesh));
    }

    /// Someone `high` points tall standing on `feet`, their clothes in `coat`,
    /// facing the way `way` points on the screen. `step` swings from -1 to 1.
    #[allow(clippy::too_many_arguments)]
    pub fn person(&self, painter: &Painter, feet: Pos2, high: f32, coat: Color32, step: f32, way: Vec2, seed: usize) {
        self.person_as(painter, feet, high, coat, step, way, seed, None);
    }

    /// The same in a chosen build: kind 2 goes with a sack on the shoulder.
    #[allow(clippy::too_many_arguments)]
    pub fn person_as(&self, painter: &Painter, feet: Pos2, high: f32, coat: Color32, step: f32, way: Vec2, seed: usize, kind: Option<usize>) {
        const NAMES: [[(&str, &str); 2]; 4] = [
            [("man0a", "man0a_coat"), ("man0b", "man0b_coat")],
            [("man1a", "man1a_coat"), ("man1b", "man1b_coat")],
            [("man2a", "man2a_coat"), ("man2b", "man2b_coat")],
            [("man3a", "man3a_coat"), ("man3b", "man3b_coat")],
        ];
        // Men and women mostly; a few labourers, fewer merchants.
        let kind = kind.unwrap_or_else(|| [0, 1, 0, 1, 2, 1, 2, 3][(crate::art::jitter(seed, 85) * 8.0) as usize % 8]) % 4;
        let (body, clothes) = NAMES[kind][usize::from(step > 0.0)];
        let angle = (-way.y / SQUASH).atan2(way.x);
        let heading = ((angle / std::f32::consts::TAU * 8.0).round() as i32).rem_euclid(8) as u8;
        let unit = high / 0.5;
        let lift = Vec2::new(0.0, -step.abs() * high * 0.02);
        painter.add(Shape::ellipse_filled(feet, Vec2::new(high * 0.2, high * 0.07), Color32::from_black_alpha(60)));
        self.draw(painter, body, heading, feet + lift, unit, 0.0, Color32::WHITE);
        self.draw(painter, clothes, heading, feet + lift, unit, 0.0, coat);
    }

    /// A trader's vehicle about `long` points long, going the way `way` points
    /// on the screen. It rocks on water and jolts on land as it goes.
    #[allow(clippy::too_many_arguments)]
    pub fn vehicle(&self, painter: &Painter, craft: Craft, loaded: bool, at: Pos2, long: f32, way: Vec2, time: f64, seed: usize, moving: bool) {
        let name = match (craft, loaded) {
            (Craft::Mule, false) => "mule",
            (Craft::Mule, true) => "mule_full",
            (Craft::Cart, false) => "cart",
            (Craft::Cart, true) => "cart_full",
            (Craft::Barge, false) => "barge",
            (Craft::Barge, true) => "barge_full",
            (Craft::SteamBarge, false) => "steambarge",
            (Craft::SteamBarge, true) => "steambarge_full",
            (Craft::Train, false) => "train",
            (Craft::Train, true) => "train_full",
            // At rest their canvas is furled.
            (Craft::Sail, _) if !moving => "cog_moored",
            (Craft::Ship, _) if !moving => "fullrig_moored",
            (Craft::Sail, _) => "cog",
            (Craft::Ship, _) => "fullrig",
            (Craft::Steam, _) => "steamer",
        };
        // Beasts of burden are drawn to the same measure as the men beside
        // them, not to the bold size of their pictures.
        let long = long
            * match craft {
                Craft::Mule => 0.72,
                Craft::Cart => 0.8,
                _ => 1.0,
            };
        let length = length(craft);
        use std::f32::consts::{PI, TAU};
        let want = (-way.y / SQUASH).atan2(way.x);
        let afloat = matches!(craft, Craft::Barge | Craft::SteamBarge | Craft::Sail | Craft::Ship | Craft::Steam);
        // A ship or a cart comes round a little at a time. One not seen a
        // moment ago, or found somewhere else, is taken as it lies.
        let angle = {
            let mut helm = self.helm.borrow_mut();
            let key = (craft as u8, seed);
            let angle = match helm.get(&key) {
                Some(h) if time - h.time < 0.5 && h.at.distance(at) < long * 2.0 => {
                    // Radians a second: a ship is slow to answer.
                    let rate = if afloat { 1.3 } else { 2.6 };
                    come_round(h.angle, want, rate * (time - h.time).max(0.0) as f32)
                }
                _ => want,
            };
            helm.insert(key, Helm { angle, at, time });
            angle
        };
        let round = 32;
        let heading = ((angle / TAU * round as f32).round() as i32).rem_euclid(round) as u8;
        // The last few degrees are made up by tilting the picture, so that it
        // lies exactly along the way it goes.
        let seen = |a: f32| (a.sin() * SQUASH).atan2(a.cos());
        let short = seen(angle) - seen(f32::from(heading) * TAU / round as f32);
        let lean = -((short + PI).rem_euclid(TAU) - PI);
        let phase = seed as f32 * 1.7;
        let t = time as f32;
        let (lift, roll) = if afloat {
            ((t * 1.9 + phase).sin() * long * 0.018, (t * 1.3 + phase).sin() * 0.045)
        } else if moving {
            (-(t * 9.0 + phase).sin().abs() * long * 0.022, (t * 9.0 + phase).sin() * 0.012)
        } else {
            (0.0, 0.0)
        };
        if afloat && moving {
            // Foam trailing astern.
            let back = -way.normalized() * long;
            for k in 1..6 {
                let f = k as f32 / 6.0;
                let spread = Vec2::new(-back.y, back.x) * f * 0.16;
                let from = at + back * (0.3 + f * 0.6);
                let fade = Color32::from_white_alpha((90.0 * (1.0 - f)) as u8);
                painter.circle_filled(from + spread, long * 0.035, fade);
                painter.circle_filled(from - spread, long * 0.035, fade);
            }
        }
        if afloat && !moving {
            // The water stirring about a hull at rest.
            let pulse = 0.96 + 0.04 * (t * 1.6 + phase).sin();
            let ring = Vec2::new(long * 0.46, long * 0.16) * pulse;
            painter.add(Shape::ellipse_stroke(at + Vec2::new(0.0, long * 0.04), ring, egui::Stroke::new((long * 0.012).max(0.8), Color32::from_white_alpha(65))));
        }
        self.draw(painter, name, heading, at + Vec2::new(0.0, lift), long / length, roll + lean, Color32::WHITE);
        let ahead = way.normalized();
        // A funnel's place, so far along the craft and so far up. Under way it
        // always smokes; at rest now and then.
        let funnel = match craft {
            Craft::Steam => Some((-0.13, 0.38)),
            Craft::SteamBarge => Some((-0.36, 0.42)),
            Craft::Train => Some((0.26, 0.36)),
            _ => None,
        };
        if let Some((along, up)) = funnel.filter(|_| moving || (t * 0.4 + phase).sin() > 0.0) {
            let top = at + ahead * along * long - Vec2::new(0.0, up * long);
            crate::art::smoke(painter, top, long * if moving { 0.16 } else { 0.08 }, time, seed);
        }
        if matches!(craft, Craft::Sail | Craft::Ship) && long >= 36.0 {
            let mast = at - Vec2::new(0.0, long * 0.77);
            let flutter = (t * 4.5 + phase).sin() * long * 0.015;
            let colour = [Color32::from_rgb(178, 44, 40), Color32::from_rgb(44, 78, 140), Color32::from_rgb(210, 166, 50), Color32::from_rgb(60, 112, 70)][seed % 4];
            painter.add(Shape::convex_polygon(vec![mast, mast + Vec2::new(long * 0.14, long * 0.02 + flutter), mast + Vec2::new(0.0, long * 0.045)], colour, egui::Stroke::NONE));
        }
    }
}

#[cfg(test)]
mod helm_tests {
    #[test]
    fn a_turn_takes_the_short_way_and_no_more_than_allowed() {
        let near = |a: f32, b: f32| assert!((a - b).abs() < 1e-4, "{a} {b}");
        near(super::come_round(0.0, 1.0, 0.25), 0.25);
        near(super::come_round(0.0, 0.1, 0.25), 0.1);
        near(super::come_round(3.0, -3.0, 0.1), 3.1);
        near(super::come_round(0.0, -3.1, 0.1), 0.1);
    }
}
