//! Comings and goings in the town being looked at. A day in the model passes
//! in a moment, so each call is played out over a few seconds of real time,
//! as many at once as there are bays and berths.

use crate::art;
use crate::sprites::{SQUASH, Sprites};
use crate::{hex, icons};
use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Vec2};
use sim_core::{Move, World};

const BAYS: usize = 4;
const BERTHS: usize = 4;
/// Seconds for each part of a call.
const ARRIVE: f64 = 1.6;
const CARRY: f64 = 2.0;
const WAIT: f64 = 1.5;
const LEAVE: f64 = 1.6;

struct Call {
    trader: usize,
    mode: usize,
    bay: usize,
    start: f64,
    unload: Option<(usize, f64)>,
    load: Option<(usize, f64)>,
    /// When loading began.
    loading: f64,
}

impl Call {
    fn unloaded(&self) -> f64 {
        self.start + ARRIVE + if self.unload.is_some() { CARRY } else { 0.0 }
    }

    fn leaves(&self) -> f64 {
        match self.load {
            Some(_) => self.loading + CARRY + 0.3,
            None => self.unloaded() + WAIT,
        }
    }
}

#[derive(Default)]
pub struct Dock {
    town: usize,
    day: u64,
    calls: Vec<Call>,
    /// Arrivals and departures on the last day.
    pub arrived: usize,
    pub left: usize,
    /// Where the followed trader was last drawn, if they were about the quay
    /// or the market.
    pub seen: Option<Pos2>,
}

impl Dock {
    /// Forgets everything if the view has moved elsewhere.
    pub fn watch(&mut self, w: &World, town: usize) {
        if town != self.town || w.day < self.day {
            *self = Dock { town, day: w.day, ..Dock::default() };
        }
    }

    /// Takes note of the day just stepped.
    pub fn observe(&mut self, w: &World, now: f64) {
        self.day = w.day;
        (self.arrived, self.left) = (0, 0);
        let here = self.town;
        for m in w.moves.iter().filter(|m| m.town() == here) {
            match *m {
                Move::Arrived { trader, .. } => {
                    self.arrived += 1;
                    self.call(w, trader, now);
                }
                Move::Unloaded { trader, good, amount, .. } => {
                    if let Some(k) = self.call(w, trader, now) {
                        self.calls[k].unload = Some((good, amount));
                    }
                }
                Move::Loaded { trader, good, amount, .. } => {
                    self.left += 1;
                    if let Some(k) = self.call(w, trader, now) {
                        let call = &mut self.calls[k];
                        call.load = Some((good, amount));
                        call.loading = now.max(call.unloaded());
                    }
                }
                // Ordered food comes in the town's own wagons, not a trader's.
                Move::Delivered { .. } | Move::Queued { .. } | Move::Departed { .. } => {}
            }
        }
    }

    /// The trader's call, begun now if there is a free place for it.
    fn call(&mut self, w: &World, trader: usize, now: f64) -> Option<usize> {
        self.calls.retain(|c| now < c.leaves() + LEAVE);
        if let Some(k) = self.calls.iter().position(|c| c.trader == trader) {
            return Some(k);
        }
        let mode = w.traders[trader].mode;
        let boat = w.config.transports[mode].quay;
        let places = if boat { BERTHS } else { BAYS };
        let bay = (0..places).find(|&b| {
            !self.calls.iter().any(|c| c.bay == b && w.config.transports[c.mode].quay == boat)
        })?;
        self.calls.push(Call { trader, mode, bay, start: now, unload: None, load: None, loading: 0.0 });
        Some(self.calls.len() - 1)
    }

    /// Drops the calls under way; how the town is viewed stays.
    pub fn forget(&mut self) {
        self.calls.clear();
    }

    pub fn holds(&self, trader: usize) -> bool {
        self.calls.iter().any(|c| c.trader == trader)
    }

    /// Draws the calls under way. `route` gives where a bay's callers come
    /// from, stop and go to; `bend` holds a land caller to the road and
    /// `store` gives the door of a good's store.
    pub fn draw(
        &mut self,
        painter: &Painter,
        art: &Sprites,
        w: &World,
        now: f64,
        bu: f32,
        seaward: Vec2,
        follow: Option<usize>,
        route: &dyn Fn(bool, usize) -> (Pos2, Pos2, Pos2),
        bend: &dyn Fn(Pos2) -> Pos2,
        store: &dyn Fn(usize) -> Pos2,
    ) {
        self.calls.retain(|c| now < c.leaves() + LEAVE);
        let unit = bu / 27.0;
        let mut seen = None;
        for c in &self.calls {
            let transport = &w.config.transports[c.mode];
            let craft = transport.craft();
            // In along the road or up the water, and on again.
            let (from, stop, to) = route(transport.quay, c.bay);
            let ease = |t: f64| {
                let t = t.clamp(0.0, 1.0) as f32;
                t * t * (3.0 - 2.0 * t)
            };
            // Ships swing in from seaward to lie along the pier, and swing
            // out again; carts go straight along, held to the road.
            let bow = if transport.quay { seaward * 5.0 * bu } else { Vec2::ZERO };
            let arc = |a: Pos2, m: Pos2, b: Pos2, t: f32| a.lerp(m, t).lerp(m.lerp(b, t), t);
            let at = |time: f64| -> Pos2 {
                if time < c.start + ARRIVE {
                    let t = ease((time - c.start) / ARRIVE);
                    if transport.quay { arc(from, stop + bow, stop, t) } else { bend(from.lerp(stop, t)) }
                } else if time < c.leaves() {
                    if transport.quay { stop } else { bend(stop) }
                } else {
                    let t = ease((time - c.leaves()) / LEAVE);
                    if transport.quay { arc(stop, stop + bow, to, t) } else { bend(stop.lerp(to, t)) }
                }
            };
            let pos = at(now);
            let moving = now < c.start + ARRIVE || now >= c.leaves();
            // The way it moves over the next instant; a road turns its carts.
            let ahead = at(now + 0.06) - pos;
            let ahead = if ahead.length() > 0.01 { ahead } else { pos - at(now - 0.06) };
            let moored = -seaward;
            let way = if !moving {
                if transport.quay { moored } else { at(c.leaves() + 0.2) - pos }
            } else if transport.quay && now >= c.leaves() {
                // It comes round from how it lay, and does not flip.
                turned(moored, ahead, ease((now - c.leaves()) / (LEAVE * 0.45)))
            } else {
                ahead
            };
            // What is aboard changes as it is carried off and on.
            let unloading = c.start + ARRIVE;
            let aboard = if now < unloading + CARRY * 0.6 && c.unload.is_some() {
                c.unload.map(|l| l.0)
            } else if c.load.is_some() && now > c.loading + CARRY * 0.6 {
                c.load.map(|l| l.0)
            } else {
                None
            };
            let long = bu * if transport.quay { 2.2 } else if craft == sim_core::config::Craft::Mule { 0.75 } else { 1.25 };
            art.vehicle(painter, craft, aboard.is_some(), pos, long, way, now, c.trader, moving);
            if follow == Some(c.trader) {
                seen = Some(pos);
                painter.circle_stroke(pos, long * 0.7, eframe::egui::Stroke::new(2.5, crate::PICKED));
            }
            let r = long * 0.5;
            for (lot, begin, off) in [(c.unload, unloading, true), (c.load, c.loading, false)] {
                let Some((g, amount)) = lot else { continue };
                if now < begin || now > begin + CARRY {
                    continue;
                }
                let good = &w.config.goods[g];
                let door = store(g);
                let (a, b) = if off { (stop, door) } else { (door, stop) };
                // Porters one behind another.
                for k in 0..4 {
                    let t = ((now - begin) / CARRY) * 1.6 - f64::from(k) * 0.2;
                    if !(0.0..=1.0).contains(&t) {
                        continue;
                    }
                    let feet = a + (b - a) * t as f32;
                    let h = 0.55 * bu;
                    let step = ((now * 9.0) as f32 + k as f32).sin();
                    art.person(painter, feet, h, Color32::from_rgb(170, 120, 60), step, b - a, c.trader * 4 + k as usize);
                    icons::draw(painter, good.icon, feet - Vec2::new(0.0, h * 1.25), 6.0 * unit, hex(&good.color));
                }
                let text = format!("{}{} {}", if off { "\u{2193} " } else { "\u{2191} " }, crate::real::load(&w.config, amount * good.bulk), good.name);
                let font = FontId::proportional(12.0);
                let spot = stop + Vec2::new(0.0, r * 1.5);
                let galley = painter.layout_no_wrap(text.clone(), font.clone(), art::INK);
                let back = eframe::egui::Rect::from_center_size(spot, galley.size() + Vec2::new(8.0, 2.0));
                painter.rect_filled(back, 3.0, Color32::from_white_alpha(220));
                painter.text(spot, Align2::CENTER_CENTER, text, font, art::INK);
            }
        }
        self.seen = seen;
    }
}

/// A heading on the screen a share of the way round from one to another, the
/// short way, measured over the ground.
fn turned(from: Vec2, to: Vec2, share: f32) -> Vec2 {
    use std::f32::consts::{PI, TAU};
    let angle = |v: Vec2| (-v.y / SQUASH).atan2(v.x);
    let (a, b) = (angle(from), angle(to));
    let a = a + ((b - a + PI).rem_euclid(TAU) - PI) * share;
    Vec2::new(a.cos(), -a.sin() * SQUASH)
}

#[cfg(test)]
mod heading_tests {
    use super::*;

    #[test]
    fn turns_go_the_short_way() {
        let west = Vec2::new(-1.0, 0.0);
        let north = Vec2::new(0.0, -1.0);
        let half = turned(west, north, 0.5);
        assert!(half.x < 0.0 && half.y < 0.0, "{half:?}");
    }
}
