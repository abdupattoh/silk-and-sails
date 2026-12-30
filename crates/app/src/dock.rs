//! Comings and goings in the town being looked at. A day in the model passes
//! in a moment, so each call is played out in real time, as many at once as
//! there are bays and berths, everyone going at their own pace along the ways.

use crate::art;
use crate::plan::Plan;
use sim_core::config::Look;
use crate::layer::Layer;
use crate::sprites::SQUASH;
use crate::{hex, street};
use eframe::egui::{Align2, Color32, FontId, Pos2, Vec2};
use sim_core::{Move, World};

const BAYS: usize = 4;
const BERTHS: usize = 4;
/// Paces over the ground, in units of the models a second.
const LADEN: f32 = 0.55;
const EMPTY: f32 = 0.8;
const CART: f32 = 1.1;
const SHIP: f32 = 0.7;
/// Seconds a caller waits who has nothing to carry.
const WAIT: f64 = 2.0;
/// The longest a town waits on one caller's porters, in seconds.
const MOST_CARRY: f64 = 40.0;
const PORTERS: usize = 4;
/// Porters walk this far behind one another.
const APART: f32 = 1.2;
/// How many boats ride waiting beside the piers, ahead of those in the roads.
pub const MOORED: usize = 6;
/// How far out from the piers' roots boats cross a screened basin.
const CHANNEL: f32 = 4.4;

struct Call {
    trader: usize,
    mode: usize,
    bay: usize,
    start: f64,
    unload: Option<(usize, f64)>,
    load: Option<(usize, f64)>,
    /// How long coming in, each lot's carrying and going take: known once the
    /// ground to be covered is.
    arrive: f64,
    carry: [f64; 2],
    leave: f64,
}

impl Call {
    fn unloaded(&self) -> f64 {
        self.start + self.arrive + self.carry[0]
    }

    fn leaves(&self) -> f64 {
        if self.arrive <= 0.0 {
            return f64::MAX;
        }
        self.unloaded() + if self.load.is_some() { self.carry[1] + 0.5 } else { WAIT }
    }
}

/// Ordered food being carted in to store.
struct Dray {
    good: usize,
    start: f64,
    long: f64,
}

#[derive(Default)]
pub struct Dock {
    town: usize,
    day: u64,
    calls: Vec<Call>,
    drays: Vec<Dray>,
    /// Those turned away for want of room on the last day.
    queued: Vec<usize>,
    /// Arrivals and departures on the last day.
    pub arrived: usize,
    pub left: usize,
    /// Where the followed trader was last drawn, if they were about the quay
    /// or the market.
    pub seen: Option<Pos2>,
    /// The card of what was last tapped, and where.
    pub pinned: Option<(crate::cards::Card, Pos2)>,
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
        self.queued.clear();
        self.drays.retain(|d| d.long <= 0.0 || now < d.start + d.long);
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
                        self.calls[k].load = Some((good, amount));
                    }
                }
                // Ordered food comes in the town's own wagons, not a trader's.
                Move::Delivered { good, .. } => {
                    if self.drays.len() < 3 {
                        self.drays.push(Dray { good, start: now + self.drays.len() as f64 * 2.0, long: 0.0 });
                    }
                }
                Move::Queued { trader, .. } => {
                    if !self.queued.contains(&trader) {
                        self.queued.push(trader);
                    }
                }
                Move::Departed { .. } => {}
            }
        }
    }

    /// The trader's call, begun now if there is a free place for it.
    fn call(&mut self, w: &World, trader: usize, now: f64) -> Option<usize> {
        self.calls.retain(|c| now < c.leaves() + c.leave);
        if let Some(k) = self.calls.iter().position(|c| c.trader == trader) {
            return Some(k);
        }
        let mode = w.traders[trader].mode;
        let boat = w.config.transports[mode].quay;
        let places = if boat { BERTHS } else { BAYS };
        let bay = (0..places).find(|&b| {
            !self.calls.iter().any(|c| c.bay == b && w.config.transports[c.mode].quay == boat)
        })?;
        self.calls.push(Call { trader, mode, bay, start: now, unload: None, load: None, arrive: 0.0, carry: [0.0; 2], leave: 0.0 });
        Some(self.calls.len() - 1)
    }

    /// Drops the calls under way; how the town is viewed stays.
    pub fn forget(&mut self) {
        self.calls.clear();
        self.drays.clear();
        self.queued.clear();
    }

    pub fn holds(&self, trader: usize) -> bool {
        self.calls.iter().any(|c| c.trader == trader)
    }

    /// Draws the calls under way, the carts bringing ordered food in and those
    /// waiting for room. `route` gives where a bay's callers come from, stop
    /// and go to; `bend` holds a land caller to the road.
    #[allow(clippy::too_many_arguments)]
    pub fn draw<'a>(&mut self, later: &mut Layer<'a>, w: &World, now: f64, plan: &Plan, follow: Option<usize>, route: &dyn Fn(bool, usize) -> (Pos2, Pos2, Pos2), bend: &dyn Fn(Pos2) -> Pos2) {
        self.calls.retain(|c| now < c.leaves() + c.leave);
        let (bu, seaward) = (plan.bu, plan.seaward);
        let mut seen = None;
        for c in &mut self.calls {
            let transport = &w.config.transports[c.mode];
            let craft = transport.craft();
            // In along the road or up the water, and on again.
            let (from, stop, to) = route(transport.quay, c.bay);
            // With no pier free to lie against, or too great for a bare
            // landing, a ship anchors out and a boat plies between.
            let piers = plan.piers.len().max(1);
            let great = !matches!(craft, sim_core::config::Craft::Barge | sim_core::config::Craft::SteamBarge);
            let off_beach = transport.quay && plan.harbour && (c.bay >= 2 * piers || (plan.port == 0 && great));
            // The lane beside a pier that serves this bay.
            let beam = half_beam(craft);
            let served = if c.bay < 2 * piers { c.bay } else if (c.bay - 2 * piers) % 2 == 0 { 0 } else { 2 * piers - 1 };
            let stop = match (transport.quay && plan.harbour, off_beach) {
                (true, _) => berth(plan, c.bay, off_beach, beam),
                _ => stop,
            };
            // Callers are taken up a little way out.
            let near = |p: Pos2| stop + (p - stop).normalized() * p.distance(stop).min(12.0 * bu);
            // Boats come by the water and go back the same way.
            let water = (transport.quay && plan.harbour).then(|| way_in(plan, stop));
            let (from, to) = (near(from), near(to));
            // Where porters meet the boat: for a ship anchored out, where its
            // ferry comes ashore.
            let shore_end = if off_beach { lane(plan, served, half_beam(sim_core::config::Craft::Barge)) + seaward * 0.9 * bu } else { stop };
            // The porters' way from a good's store to where this one stands.
            let way_for = |g: usize| {
                let stop = shore_end;
                if let (true, Some(shed)) = (transport.quay && plan.harbour, &plan.shed) {
                    let mut way = vec![shed.at];
                    way.extend(gangway(plan.piers[served % plan.piers.len()], seaward, bu, plan.port, stop));
                    return way;
                }
                let mut way = plan.net.path(w.store_of(g), stop).unwrap_or_else(|| vec![plan.stores[w.store_of(g)].at]);
                way.push(stop);
                way
            };
            if c.arrive <= 0.0 {
                let pace = bu * if transport.quay { SHIP } else { CART };
                let long = |end: Pos2| water.as_ref().map_or(end.distance(stop), |w| street::length(w));
                c.arrive = f64::from((long(from) / pace).max(1.0));
                c.leave = f64::from((long(to) / pace).max(1.0));
            }
            for (k, lot) in [c.unload, c.load].into_iter().enumerate() {
                if let (true, Some((g, _))) = (c.carry[k] <= 0.0, lot) {
                    let long = street::length(&way_for(g)) + (PORTERS - 1) as f32 * APART * bu;
                    c.carry[k] = f64::from(long / (LADEN * bu)).min(MOST_CARRY);
                }
            }
            let ease = |t: f64| {
                let t = t.clamp(0.0, 1.0) as f32;
                t * t * (3.0 - 2.0 * t)
            };
            // Ships swing in from seaward to lie along the pier, and swing
            // out again; carts go straight along, held to the road.
            let (start, arrive, leaves, leave) = (c.start, c.arrive, c.leaves(), c.leave);
            let at = |time: f64| -> Pos2 {
                let afloat = |share: f32| water.as_ref().map(|w| street::at(w, share * street::length(w)).0);
                if time < start + arrive {
                    let t = ease((time - start) / arrive);
                    if let Some(p) = afloat(t) { p } else { bend(from.lerp(stop, t)) }
                } else if time < leaves {
                    if water.is_some() { stop } else { bend(stop) }
                } else {
                    let t = ease((time - leaves) / leave);
                    if let Some(p) = afloat(1.0 - t) { p } else { bend(stop.lerp(to, t)) }
                }
            };
            let pos = at(now);
            let moving = now < start + arrive || now >= leaves;
            // A boat heads along its lane: a heading taken from how far it has
            // just moved is all noise as it comes to rest or pulls away.
            let along = |share: f32| water.as_ref().map(|w| street::at(w, share.clamp(0.0, 1.0) * street::length(w)).1);
            // The way it moves over the next instant; a road turns its carts.
            let ahead = at(now + 0.06) - pos;
            let ahead = if ahead.length() > 0.01 { ahead } else { pos - at(now - 0.06) };
            let moored = -seaward;
            let way = if !moving {
                if transport.quay { moored } else { at(leaves + 0.2) - pos }
            } else if transport.quay && now >= leaves {
                // It comes round from how it lay, and does not flip.
                let t = (now - leaves) / leave;
                let out = along(1.0 - ease(t)).map_or(ahead, |run| -run);
                turned(moored, out, ease(t / 0.45))
            } else if transport.quay {
                // And settles to how it will lie over the last of the way in.
                let t = (now - start) / arrive;
                along(ease(t)).map_or(ahead, |run| turned(run, moored, ease((t - 0.7) / 0.3)))
            } else {
                ahead
            };
            // What is aboard changes as it is carried off and on.
            let unloading = start + arrive;
            let loading = c.unloaded();
            let aboard = if now < unloading + c.carry[0] * 0.5 && c.unload.is_some() {
                c.unload.map(|l| l.0)
            } else if c.load.is_some() && now > loading + c.carry[1] * 0.5 {
                c.load.map(|l| l.0)
            } else {
                None
            };
            let long = bu * crate::sprites::length(craft);
            // Alongside a quay: made fast to the pier beside, with a plank across
            // while goods are handled.
            let depth = if transport.quay && plan.harbour { drawn_at(plan, c.bay, pos) } else { pos.y };
            let beside = plan.piers.get(c.bay % plan.piers.len().max(1)).filter(|_| transport.quay && plan.harbour && plan.port > 0 && !moving && !off_beach && bu >= 18.0 && pos.distance(berth(plan, c.bay, false, beam)) < 0.5 * bu);
            if let Some(&root) = beside {
                let side = seaward.rot90();
                // To the edge of the deck.
                let gap = (root - pos).dot(side);
                let toward = side * (gap - gap.signum() * DECK * bu);
                let (painter, working) = (later.painter, now >= start + arrive && now <= leaves);
                later.add(depth - 0.02 * bu, move || {
                    let rope = eframe::egui::Stroke::new((0.02 * bu).max(1.0), Color32::from_rgb(96, 78, 52));
                    for end in [-1.0_f32, 1.0] {
                        let on = pos + seaward * end * long * 0.34;
                        let post = pos + toward + seaward * end * long * 0.45;
                        let sag = on.lerp(post, 0.5) + Vec2::new(0.0, 0.06 * bu);
                        // Two strokes: one line bent back on itself throws a
                        // spike across the whole view.
                        painter.line_segment([on, sag], rope);
                        painter.line_segment([sag, post], rope);
                    }
                    if working {
                        painter.line_segment([pos + toward, pos + toward * 0.25], eframe::egui::Stroke::new(0.14 * bu, Color32::from_rgb(140, 108, 68)));
                    }
                });
            }
            later.vehicle_on(depth, craft, aboard.is_some(), pos, long, way, now, c.trader, moving);
            if off_beach && !moving {
                let phase = ((now - start) * 0.25).fract() as f32;
                let out = 1.0 - (2.0 * phase - 1.0).abs();
                let alongside = stop - (stop - shore_end).normalized() * long * 0.6;
                let boat = shore_end.lerp(alongside, out);
                let run = alongside - shore_end;
                later.vehicle(sim_core::config::Craft::Barge, phase < 0.5, boat, 0.6 * bu, if phase < 0.5 { run } else { -run }, now, c.trader + 1, true);
            }
            if follow == Some(c.trader) {
                seen = Some(pos);
                let painter = later.painter;
                later.over(move || {
                    painter.circle_stroke(pos, long * 0.7, eframe::egui::Stroke::new(2.5, crate::PICKED));
                });
            }
            for (k, (lot, begin, off)) in [(c.unload, unloading, true), (c.load, loading, false)].into_iter().enumerate() {
                let Some((g, amount)) = lot else { continue };
                // The empty walk back goes on after the last load is in.
                if now < begin || now > begin + c.carry[k] * 2.0 {
                    continue;
                }
                let mut way = way_for(g);
                if off {
                    way.reverse();
                }
                let deck = (transport.quay && plan.harbour).then(|| (plan.piers[served % plan.piers.len()], seaward));
                porters(later, w, g, &way, (now - begin) as f32, bu, c.trader * 4, deck);
                // Between the shed and the store it goes by cart.
                if let (true, Some(shed)) = (transport.quay && plan.harbour, &plan.shed) {
                    cart_run(later, plan, w.store_of(g), shed.at, (now - begin) as f32, off, g);
                }
                if now <= begin + c.carry[k] {
                    let done = ((now - begin) / c.carry[k].max(1e-9)).clamp(0.0, 1.0) as f32;
                    let text = format!("{} {}", if off { "Unloading" } else { "Loading" }, crate::real::named(&w.config, g, amount));
                    // The stack ashore grows as a boat is emptied and shrinks
                    // as one is filled.
                    let left = if off { done } else { 1.0 - done };
                    if left > 0.05 {
                        let heap = way_for(g)[0] + Vec2::new(0.45 * bu, 0.15 * bu);
                        later.draw("heap", 0, heap, bu * (0.5 + 0.8 * left), 0.0, hex(&w.config.goods[g].color));
                    }
                    let font = FontId::proportional(12.0);
                    let spot = stop + Vec2::new(0.0, long * 0.75);
                    let painter = later.painter;
                    later.over(move || {
                        let galley = painter.layout_no_wrap(text.clone(), font.clone(), art::INK);
                        let back = eframe::egui::Rect::from_center_size(spot, galley.size() + Vec2::new(8.0, 2.0));
                        painter.rect_filled(back, 3.0, Color32::from_white_alpha(220));
                        painter.text(spot, Align2::CENTER_CENTER, text, font, art::INK);
                        let bar = eframe::egui::Rect::from_min_size(back.left_bottom() + Vec2::new(0.0, 1.0), Vec2::new(back.width(), 4.0));
                        painter.rect_filled(bar, 2.0, Color32::from_white_alpha(220));
                        painter.rect_filled(eframe::egui::Rect::from_min_size(bar.min, Vec2::new(bar.width() * done, 4.0)), 2.0, Color32::from_rgb(70, 120, 60));
                    });
                }
            }
        }
        self.drays(later, w, now, plan);
        self.queue(later, w, now, plan);
        self.seen = seen;
    }

    /// Carts of ordered food from the road, or the quay, to their store, and
    /// home empty.
    fn drays(&mut self, later: &mut Layer, w: &World, now: f64, plan: &Plan) {
        let bu = plan.bu;
        for d in &mut self.drays {
            let from = plan.shed.map_or(plan.road[0], |p| p.at);
            let store = w.store_of(d.good);
            let Some(mut way) = plan.net.path(store, from) else { continue };
            way.reverse();
            let long = street::length(&way);
            d.long = f64::from(2.0 * long / (CART * bu)).max(1.0);
            let gone = (now - d.start) as f32 * CART * bu;
            if gone < 0.0 || gone > 2.0 * long {
                continue;
            }
            let loaded = gone < long;
            let (mut pos, mut run) = street::at(&way, if loaded { gone } else { 2.0 * long - gone });
            if !loaded {
                run = -run;
            }
            pos += Vec2::new(-run.y, run.x) * 0.2 * bu;
            later.vehicle(sim_core::config::Craft::Cart, loaded, pos, crate::sprites::length(sim_core::config::Craft::Cart) * bu, run, now, d.good, true);
        }
    }

    /// Those with no room wait outside: boats at anchor, carts along the road.
    fn queue(&self, later: &mut Layer, w: &World, now: f64, plan: &Plan) {
        let bu = plan.bu;
        let (mut boats, mut carts) = (0, 0);
        for &i in &self.queued {
            let Some(t) = w.traders.get(i) else { continue };
            let transport = &w.config.transports[t.mode];
            let (pos, way, long) = if transport.quay {
                let Some(&pos) = plan.waiting.get(MOORED + boats).filter(|_| boats < 8) else { continue };
                boats += 1;
                (pos, plan.seaward.rot90(), crate::sprites::length(transport.craft()) * bu)
            } else {
                if carts >= 8 {
                    continue;
                }
                let back = (1.0 + 1.6 * carts as f32) * bu;
                let inland = plan.road.first().is_some_and(|&p| !plan.by_water(p));
                let (pos, run) = street::at(&plan.road, if inland { back } else { street::length(&plan.road) - back });
                carts += 1;
                (pos + Vec2::new(run.y, -run.x) * 0.4 * bu, run, crate::sprites::length(transport.craft()) * bu)
            };
            later.vehicle(transport.craft(), t.carries().is_some(), pos, long, way, now, i, false);
        }
    }
}

/// A cart going to and fro between a store and the landing shed, laden on the
/// way up from the water, or on the way down to it.
fn cart_run(later: &mut Layer, plan: &Plan, store: usize, shed: Pos2, gone: f32, outward: bool, seed: usize) {
    let bu = plan.bu;
    let Some(mut way) = plan.net.path(store, shed) else { return };
    if !outward {
        way.reverse();
    }
    let long = street::length(&way);
    if long < 0.5 * bu {
        return;
    }
    let far = (gone * CART * bu) % (2.0 * long);
    let loaded = far < long;
    let (mut pos, mut run) = street::at(&way, if loaded { far } else { 2.0 * long - far });
    if !loaded {
        run = -run;
    }
    pos += Vec2::new(-run.y, run.x) * 0.2 * bu;
    later.vehicle(sim_core::config::Craft::Cart, loaded, pos, crate::sprites::length(sim_core::config::Craft::Cart) * bu, run, f64::from(gone), seed, true);
}

/// The way from a pier's root to a boat: out along the planks until abreast
/// of it, then over the gangway. A boat with no pier beside it is loaded from
/// the pier's root, so that no one walks on the water.
fn gangway(root: Pos2, seaward: Vec2, bu: f32, port: u8, boat: Pos2) -> Vec<Pos2> {
    let side = seaward.rot90();
    let across = (boat - root).dot(side);
    if across.abs() > 1.2 * bu {
        return vec![root];
    }
    // The shortest pier drawn for a port of this size, less a plank.
    let long = if port == 0 { 1.45 } else { 2.55 };
    let on = root + seaward * ((boat - root).dot(seaward) / bu).clamp(0.0, long) * bu;
    // Part way over: between the edge of the deck and the middle of the boat.
    vec![root, on, on + side * across.clamp(-0.3 * bu, 0.3 * bu)]
}

/// A file of porters carrying a good along a way, each walking back empty once
/// theirs is set down, `gone` seconds after the first set out.
#[allow(clippy::too_many_arguments)]
fn porters(later: &mut Layer, w: &World, g: usize, way: &[Pos2], gone: f32, bu: f32, seed: usize, deck: Option<(Pos2, Vec2)>) {
    let good = &w.config.goods[g];
    let long = street::length(way);
    for k in 0..PORTERS {
        let out = gone * LADEN * bu - k as f32 * APART * bu;
        if out < 0.0 {
            continue;
        }
        let back = (out - long) / LADEN * EMPTY;
        let laden = out <= long;
        if !laden && back > long {
            continue;
        }
        let (spot, mut run) = street::at(way, if laden { out } else { long - back });
        if !laden {
            run = -run;
        }
        // Keeping to the right, so that the two streams pass.
        let mut feet = spot + Vec2::new(-run.y, run.x) * 0.2 * bu;
        // Out on the planks there is less room to pass, and they stay drawn
        // over the pier. Only the drawing order is changed: moved down the
        // screen they would be standing on the water.
        let mut depth = f32::MIN;
        if let Some((root, _)) = deck.filter(|&(root, sea)| (spot - root).dot(sea) > 0.01 * bu) {
            feet = spot + Vec2::new(0.0, if laden { 0.1 } else { 0.03 } * bu);
            depth = root.y + 0.02 * bu;
        }
        let h = crate::scene::PERSON * bu;
        let step = ((out / bu) * 4.5).sin();
        // Laden, they carry a sack the colour of the good; empty-handed, none.
        let coat = if laden { hex(&good.color) } else { Color32::from_rgb(140, 118, 88) };
        later.person_on(depth, feet, h, coat, step, run, seed + k, Some(if laden { 2 } else { 0 }));
    }
}

/// Apprentices going between each working shop and the stores: its goods in,
/// and what it needs back.
pub fn shuttles(later: &mut Layer, w: &World, s: usize, plan: &Plan, now: f64) {
    let bu = plan.bu;
    let id = |name: &str| w.config.goods.iter().position(|g| g.name == name);
    let town = &w.settlements[s];
    // Farm carts come in by the road to the store of what they grew, and go
    // home empty.
    let farm = town.sites.iter().find(|x| x.made > 0.1 && matches!(w.config.recipes[x.recipe].look, Look::Farm));
    if let Some(g) = farm.and_then(|x| id(&w.config.recipes[x.recipe].output)) {
        // From the country only: not from where the road runs into the water.
        for (k, gate) in [plan.road.first(), plan.road.last()].into_iter().flatten().filter(|&&p| !plan.by_water(p)).enumerate() {
            let Some(mut way) = plan.net.path(w.store_of(g), *gate) else { continue };
            way.reverse();
            let long = street::length(&way);
            let turn = f64::from(2.0 * long / (CART * bu)) + 6.0;
            let gone = (((now + turn * 0.47 * k as f64) % turn) as f32) * CART * bu;
            if gone > 2.0 * long {
                continue;
            }
            let loaded = gone < long;
            let (mut pos, mut run) = street::at(&way, if loaded { gone } else { 2.0 * long - gone });
            if !loaded {
                run = -run;
            }
            pos += Vec2::new(-run.y, run.x) * 0.2 * bu;
            later.vehicle(sim_core::config::Craft::Cart, loaded, pos, crate::sprites::length(sim_core::config::Craft::Cart) * bu, run, now, k + 5, true);
        }
    }
    for (k, site) in town.sites.iter().enumerate().filter(|(_, site)| site.made > 0.1).take(10) {
        let Some(plot) = plan.sites.get(k).and_then(|p| p.first()) else { continue };
        let recipe = &w.config.recipes[site.recipe];
        let Some(out) = id(&recipe.output) else { continue };
        let needed = recipe.inputs.keys().next().and_then(|n| id(n));
        let way = |g: usize| plan.net.path(w.store_of(g), plot.at);
        let Some(mut there) = way(out) else { continue };
        there.reverse();
        let home = needed.and_then(way).unwrap_or_else(|| there.iter().rev().copied().collect());
        let (a, b) = (street::length(&there), street::length(&home));
        let pace = if needed.is_some() { LADEN } else { EMPTY };
        let (first, second) = (a / (LADEN * bu), b / (pace * bu));
        let turn = first + second + 8.0;
        let phase = ((now + f64::from(art::jitter(k, 67) * turn)) % f64::from(turn)) as f32;
        let (line, far, load) = if phase < first {
            (&there, phase * LADEN * bu, Some(out))
        } else if phase < first + second {
            (&home, (phase - first) * pace * bu, needed)
        } else {
            continue;
        };
        let (spot, run) = street::at(line, far);
        let feet = spot + Vec2::new(-run.y, run.x) * 0.2 * bu;
        let coat = load.map_or(Color32::from_rgb(120, 112, 100), |g| hex(&w.config.goods[g].color));
        later.person_as(feet, 0.23 * bu, coat, ((far / bu) * 4.5).sin(), run, 900 + k, load.map(|_| 2));
    }
}

/// How far out to sea the waterfront reaches: a coast seldom runs straight.
pub fn front(plan: &Plan) -> f32 {
    plan.shore.iter().chain(&plan.piers).map(|p| p.to_vec2().dot(plan.seaward)).fold(f32::MIN, f32::max)
}

/// A boat's way in from the open water to where it lies. Where a breakwater
/// screens the basin it comes in by the mouth, crosses the basin outside all
/// that lie there and turns up its own lane; else it comes straight in.
pub fn way_in(plan: &Plan, stop: Pos2) -> Vec<Pos2> {
    let (bu, sea, side) = (plan.bu, plan.seaward, plan.seaward.rot90());
    match plan.piers.last() {
        Some(&last) if !plan.mole.is_empty() => {
            // Clear of the longest hull at any berth, and inside the mole.
            let out = front(plan) + CHANNEL * bu;
            let channel = |p: Pos2| p + sea * (out - p.to_vec2().dot(sea));
            let gate = channel(last + side * 1.8 * bu);
            vec![channel(last + side * 4.5 * bu) + sea * 10.0 * bu, gate, channel(stop), stop]
        }
        _ => vec![stop + sea * 12.0 * bu, stop],
    }
}

/// Half the width of a port's piers, in units of the models.
pub const DECK: f32 = 0.22;
/// How far below its deck a pier stands in the water, on the screen.
pub const DROP: f32 = 0.3;

/// Half the width of a hull, in units of the models.
pub fn half_beam(craft: sim_core::config::Craft) -> f32 {
    use sim_core::config::Craft;
    if matches!(craft, Craft::Sail | Craft::Ship | Craft::Steam) { 0.42 } else { 0.32 }
}

/// How far from a pier's middle a boat lies to be made fast beside it, in
/// units of the models on the screen. `out` points from the pier to the boat.
fn beside(out: Vec2, beam: f32) -> f32 {
    // Half the deck, then half a hull, which the tilted view squeezes when it
    // lies up or down the screen from the pier. On the near side the pier's
    // piles come down the screen before there is open water.
    DECK + 0.02 + beam * Vec2::new(out.x, out.y * SQUASH).length() + DROP * out.y.max(0.0)
}

/// How far down the screen a boat counts as being, for what is drawn first. A
/// pier is drawn as one thing, where it meets the shore: a boat on its near
/// side comes after it and one on its far side before, however far out it is.
pub fn drawn_at(plan: &Plan, bay: usize, pos: Pos2) -> f32 {
    let (n, side, bu) = (plan.piers.len(), plan.seaward.rot90(), plan.bu);
    if bay >= 2 * n || (pos - plan.piers[bay % n]).dot(plan.seaward) > 6.0 * bu {
        return pos.y;
    }
    let (root, down) = (plan.piers[bay % n].y, if bay < n { -side.y } else { side.y });
    match down {
        d if d > 0.05 => pos.y.max(root + 0.06 * bu),
        d if d < -0.05 => pos.y.min(root - 0.06 * bu),
        _ => pos.y,
    }
}

/// The shore end of a bay's lane. Every bay has a straight lane of its own in
/// from the sea, so that no boat ever crosses another's: the first two either
/// side of each pier, the rest further out beyond the end piers. It starts
/// where the water does, as far out as the coast comes there.
pub fn lane(plan: &Plan, bay: usize, beam: f32) -> Pos2 {
    let (piers, side, sea, bu) = (&plan.piers, plan.seaward.rot90(), plan.seaward, plan.bu);
    let n = piers.len().max(1);
    let (pier, off) = if bay < 2 * n {
        let way = if bay < n { -1.0 } else { 1.0 };
        (piers[bay % n], way * beside(side * way, beam))
    } else {
        let m = bay - 2 * n;
        let out = 0.6 + 1.2 * (m / 2 + 1) as f32;
        if m % 2 == 0 { (piers[0], -out) } else { (piers[n - 1], out) }
    };
    let at = pier + side * off * bu;
    let along = at.to_vec2().dot(side);
    let coast = plan.shore.iter().filter(|p| (p.to_vec2().dot(side) - along).abs() < 1.2 * bu).map(|p| p.to_vec2().dot(sea)).fold(at.to_vec2().dot(sea), f32::max);
    at + sea * (coast - at.to_vec2().dot(sea))
}

/// Where a boat lies in its lane. Ships that cannot come alongside a bare
/// landing anchor well out.
pub fn berth(plan: &Plan, bay: usize, anchored: bool, beam: f32) -> Pos2 {
    let out = if anchored { 6.4 } else if plan.port == 0 { 1.0 } else { 2.4 };
    lane(plan, bay, beam) + plan.seaward * out * plan.bu
}

/// A heading on the screen a share of the way round from one to another, the
/// short way, measured over the ground.
fn turned(from: Vec2, to: Vec2, share: f32) -> Vec2 {
    use std::f32::consts::{PI, TAU};
    let angle = |v: Vec2| (-v.y / SQUASH).atan2(v.x);
    let (a, b) = (angle(from), angle(to));
    let mut round = (b - a + PI).rem_euclid(TAU) - PI;
    // Right about: the same way every time, or it dithers between the two.
    if round.abs() > PI - 0.3 {
        round = round.abs();
    }
    let a = a + round * share;
    Vec2::new(a.cos(), -a.sin() * SQUASH)
}

#[cfg(test)]
mod heading_tests {
    use super::{gangway, turned};
    use eframe::egui::{pos2, Vec2};

    #[test]
    fn porters_keep_to_the_planks() {
        let (root, sea, bu) = (pos2(100.0, 100.0), Vec2::new(-1.0, 0.0), 10.0);
        let way = gangway(root, sea, bu, 1, pos2(76.0, 106.0));
        // Straight out to sea first, and only then across to the boat.
        assert_eq!(way[1], pos2(76.0, 100.0));
        assert!((way[2].x - 76.0).abs() < 1e-3 && (way[2].y - 100.0).abs() < 0.5 * bu);
        // Never past the end of the pier, and not out to a boat with none.
        assert!(gangway(root, sea, bu, 0, pos2(30.0, 106.0))[1].x >= 100.0 - 1.5 * bu);
        assert_eq!(gangway(root, sea, bu, 1, pos2(76.0, 130.0)), vec![root]);
    }

    #[test]
    fn turns_go_the_short_way() {
        let west = Vec2::new(-1.0, 0.0);
        let north = Vec2::new(0.0, -1.0);
        let half = turned(west, north, 0.5);
        assert!(half.x < 0.0 && half.y < 0.0, "{half:?}");
    }
}
