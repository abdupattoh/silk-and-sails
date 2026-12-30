//! Things that move, held back until the buildings behind them are drawn, so
//! that whoever goes behind a house is hidden by it.

use crate::icons;
use crate::sprites::Sprites;
use eframe::egui::{Color32, Painter, Pos2, Rect, Vec2};
use sim_core::config::Craft;

pub struct Layer<'a> {
    pub painter: &'a Painter,
    art: &'a Sprites,
    items: Vec<(f32, Box<dyn FnOnce() + 'a>)>,
    /// How far down the screen the last thing stands: what it carries or wears
    /// goes with it.
    last: f32,
    /// What stands outside this is not worth drawing.
    clip: Rect,
    /// Whether the last thing was left out, and what it carries with it.
    out: bool,
}

impl<'a> Layer<'a> {
    pub fn new(painter: &'a Painter, art: &'a Sprites, clip: Rect) -> Self {
        Layer { painter, art, items: Vec::new(), last: 0.0, clip, out: false }
    }

    fn left_out(&mut self, at: Pos2) -> bool {
        self.out = !self.clip.contains(at);
        self.out
    }

    /// Something standing at `depth` down the screen.
    pub fn add(&mut self, depth: f32, draw: impl FnOnce() + 'a) {
        self.items.push((depth, Box::new(draw)));
    }

    /// Words and rings that nothing is to hide.
    pub fn over(&mut self, draw: impl FnOnce() + 'a) {
        self.add(f32::MAX, draw);
    }

    pub fn person(&mut self, feet: Pos2, high: f32, coat: Color32, step: f32, way: Vec2, seed: usize) {
        self.person_as(feet, high, coat, step, way, seed, None);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn person_as(&mut self, feet: Pos2, high: f32, coat: Color32, step: f32, way: Vec2, seed: usize, kind: Option<usize>) {
        if self.left_out(feet) {
            return;
        }
        let (art, painter) = (self.art, self.painter);
        self.last = feet.y;
        self.add(feet.y, move || art.person_as(painter, feet, high, coat, step, way, seed, kind));
    }

    /// A person standing at `feet` but drawn in turn as if no higher up the
    /// screen than `depth`: on a pier, over its planks.
    #[allow(clippy::too_many_arguments)]
    pub fn person_on(&mut self, depth: f32, feet: Pos2, high: f32, coat: Color32, step: f32, way: Vec2, seed: usize, kind: Option<usize>) {
        if self.left_out(feet) {
            return;
        }
        let (art, painter) = (self.art, self.painter);
        self.last = depth.max(feet.y);
        self.add(depth.max(feet.y), move || art.person_as(painter, feet, high, coat, step, way, seed, kind));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn vehicle(&mut self, craft: Craft, loaded: bool, at: Pos2, long: f32, way: Vec2, time: f64, seed: usize, moving: bool) {
        self.vehicle_on(at.y, craft, loaded, at, long, way, time, seed, moving);
    }

    /// The same, drawn in turn as if at `depth` down the screen.
    #[allow(clippy::too_many_arguments)]
    pub fn vehicle_on(&mut self, depth: f32, craft: Craft, loaded: bool, at: Pos2, long: f32, way: Vec2, time: f64, seed: usize, moving: bool) {
        if self.left_out(at) {
            return;
        }
        let (art, painter) = (self.art, self.painter);
        self.last = depth;
        self.add(depth, move || art.vehicle(painter, craft, loaded, at, long, way, time, seed, moving));
    }

    pub fn draw(&mut self, name: &'a str, heading: u8, at: Pos2, unit: f32, roll: f32, tint: Color32) {
        if self.left_out(at) {
            return;
        }
        let (art, painter) = (self.art, self.painter);
        self.last = at.y;
        self.add(at.y, move || art.draw(painter, name, heading, at, unit, roll, tint));
    }

    pub fn icon(&mut self, icon: sim_core::config::Icon, at: Pos2, size: f32, color: Color32) {
        if self.out {
            return;
        }
        let painter = self.painter;
        self.add(self.last, move || icons::draw(painter, icon, at, size, color));
    }

    /// The order to draw them in, the furthest first.
    pub fn sorted(&mut self) -> std::collections::VecDeque<(f32, Box<dyn FnOnce() + 'a>)> {
        let mut items = std::mem::take(&mut self.items);
        items.sort_by(|a, b| a.0.total_cmp(&b.0));
        items.into()
    }
}
