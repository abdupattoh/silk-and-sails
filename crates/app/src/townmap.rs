//! Towns as they stand on the map: where on its tile each one sits, so that a
//! town by the water stands at the water, and its plan, kept until the town
//! changes.

use crate::ground;
use crate::plan::{self, Plan, Site};
use eframe::egui::{Color32, Painter, Pos2, Shape, Stroke, Vec2};
use sim_core::map::Terrain;
use sim_core::World;

/// How far a town's middle stands back from the water, in tiles.
const BACK: f32 = 0.06;

#[derive(Default)]
pub struct Towns {
    stamp: (usize, u64),
    /// The middle of each town, in tiles, and the way to its water.
    places: Vec<(Vec2, Option<Vec2>)>,
    /// The most people each has been seen to hold.
    peaks: Vec<u32>,
    plans: Vec<Option<(plan::Key, Plan)>>,
    /// People of each town living on farmsteads, as last counted.
    pub farms: Vec<sim_core::Farmstead>,
    counted: u64,
    /// The tiles that are farmed, and a number that goes up when they change.
    pub worked: Vec<bool>,
    pub tilled: u32,
    afield: Vec<f64>,
}

fn tile_at(w: &World, tile: usize) -> Vec2 {
    let cols = w.map.width;
    Vec2::new((tile % cols) as f32 + 0.5, (tile / cols) as f32 + 0.5)
}

/// Where a town stands: at the edge of the sea or river its tile touches, or
/// else in the middle of its tile.
fn place(w: &World, s: usize) -> (Vec2, Option<Vec2>) {
    let tile = w.settlements[s].tile;
    let centre = tile_at(w, tile);
    let (cols, rows) = (w.map.width as i64, w.map.height as i64);
    let (x, y) = (tile as i64 % cols, tile as i64 / cols);
    let toward = |kind: Terrain| -> Vec2 {
        let mut sum = Vec2::ZERO;
        for (dx, dy) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy))) {
            let (a, b) = (x + dx, y + dy);
            if (dx, dy) != (0, 0) && a >= 0 && b >= 0 && a < cols && b < rows && w.map.at((b * cols + a) as usize) == kind {
                sum += Vec2::new(dx as f32, dy as f32).normalized();
            }
        }
        sum
    };
    // The sea before a river.
    for kind in [Terrain::Sea, Terrain::River] {
        let sum = toward(kind);
        if sum.length() < 0.3 {
            continue;
        }
        let way = sum.normalized();
        let shore = (1..100).map(|k| k as f32 * 0.02).find(|&d| {
            let p = centre + way * d;
            ground::wet(&w.map, p.x, p.y)
        });
        if let Some(d) = shore {
            return (centre + way * (d - BACK), Some(way));
        }
    }
    (centre, None)
}

impl Towns {
    /// Keeps up with the world: new towns, and how large each has been.
    pub fn follow(&mut self, w: &World, pack: usize) {
        let stamp = (pack, w.config.seed);
        if self.stamp != stamp || self.places.len() > w.settlements.len() {
            *self = Towns { stamp, ..Towns::default() };
        }
        for s in self.places.len()..w.settlements.len() {
            self.places.push(place(w, s));
            self.peaks.push(0);
            self.plans.push(None);
        }
        // The countryside is counted once a month.
        let month = w.day / 30 + 1;
        if self.counted != month || self.afield.len() != w.settlements.len() {
            self.counted = month;
            self.farms = w.farmsteads();
            self.afield = vec![0.0; w.settlements.len()];
            let mut worked = vec![false; w.map.width * w.map.height];
            for home in &self.farms {
                self.afield[home.town] += home.people;
                worked[home.tile] |= home.people >= 1.0;
            }
            for town in w.settlements.iter().filter(|t| t.outside.is_none() && t.population > 0) {
                worked[town.tile] = true;
            }
            // A tile or two coming and going is not worth painting the country
            // again for.
            let changed = worked.len() != self.worked.len() || worked.iter().zip(&self.worked).filter(|(a, b)| a != b).count() > worked.len() / 300;
            if changed {
                self.worked = worked;
                self.tilled += 1;
            }
        }
        for (peak, town) in self.peaks.iter_mut().zip(&w.settlements) {
            *peak = (*peak).max(town.population);
        }
    }

    /// The middle of a town, in tiles.
    pub fn at(&self, w: &World, s: usize) -> Vec2 {
        self.places.get(s).map_or_else(|| tile_at(w, w.settlements[s].tile), |p| p.0)
    }

    /// People of a town living out on farmsteads, as last counted.
    pub fn afield(&self, s: usize) -> f64 {
        self.afield.get(s).copied().unwrap_or(0.0)
    }

    /// Where ships lie at a town whose plan has been laid out, in tiles.
    pub fn quay(&self, w: &World, s: usize) -> Option<Vec2> {
        let plan = &self.plans.get(s)?.as_ref()?.1;
        let pier = plan.piers.get(plan.piers.len() / 2)?;
        Some(self.places[s].0 + (pier.to_vec2() + plan.seaward * 2.4 * plan.bu) / plan::points_a_tile(w))
    }

    /// The end of the road by which one coming from `toward` (in tiles) enters
    /// a town whose plan has been laid out.
    pub fn gate(&self, w: &World, s: usize, toward: Vec2) -> Option<Vec2> {
        let plan = &self.plans.get(s)?.as_ref()?.1;
        let ends = [*plan.road.first()?, *plan.road.last()?];
        let way = toward - self.places[s].0;
        let end = ends.into_iter().max_by(|a, b| a.to_vec2().dot(way).total_cmp(&b.to_vec2().dot(way)))?;
        Some(self.places[s].0 + end.to_vec2() / plan::points_a_tile(w))
    }

    /// Where a railway coming from `toward` (in tiles) stops at a town, and
    /// whether that is the town's own line, which runs on into its goods yard.
    /// From another side it stops short, at the edge of the houses.
    pub fn station(&self, w: &World, s: usize, toward: Vec2) -> (Vec2, bool) {
        let middle = self.at(w, s);
        let way = (toward - middle).normalized();
        let Some(plan) = self.plans.get(s).and_then(|p| p.as_ref()).map(|p| &p.1) else { return (middle, true) };
        let a_tile = plan::points_a_tile(w);
        if let Some(end) = plan.rail.last() {
            if end.to_vec2().normalized().dot(way) > 0.4 {
                return (middle + end.to_vec2() / a_tile, true);
            }
        }
        let reach = plan.houses.iter().map(|h| h.at.to_vec2()).filter(|at| at.normalized().dot(way) > 0.8).map(|at| at.length()).fold(plan.bu * 6.0, f32::max);
        (middle + way * (reach + plan.bu * 3.0) / a_tile, false)
    }

    /// The town's plan, about its own middle. Laying one out takes a while, so
    /// only as many are begun in a frame as `spare` allows; until then a town
    /// has none, or the one it had.
    pub fn plan(&mut self, w: &World, s: usize, spare: &mut u32) -> Option<&Plan> {
        let (anchor, water) = self.places[s];
        let a_tile = plan::points_a_tile(w);
        let wet = move |p: Vec2| {
            let at = anchor + p / a_tile;
            ground::wet(&w.map, at.x, at.y)
        };
        let tile = w.settlements[s].tile;
        let here = tile_at(w, tile);
        let way_to = |there: Vec2| (there - here).normalized();
        let mut gates: Vec<(Vec2, f32)> = w
            .map
            .neighbours(tile)
            .filter(|&j| w.map.road(j) > 0)
            .map(|j| (way_to(tile_at(w, j)), f32::from(w.map.road(j)) / 2.0))
            .collect();
        if gates.is_empty() {
            // No road is worn yet: head for the nearest neighbours.
            let mut near: Vec<usize> = (0..w.settlements.len()).filter(|&j| j != s && w.settlements[j].outside.is_none()).collect();
            near.sort_by(|&a, &b| {
                let d = |j: usize| (tile_at(w, w.settlements[j].tile) - here).length_sq();
                d(a).total_cmp(&d(b))
            });
            gates = near.into_iter().take(3).map(|j| (way_to(tile_at(w, w.settlements[j].tile)), 0.0)).collect();
        }
        // No street runs out into the water.
        gates.retain(|g| water.is_none_or(|way| g.0.dot(way) < 0.7));
        let site = Site { water, wet: &wet, gates, peak: self.peaks[s], afield: self.afield[s] };
        let key = plan::key(w, s, &site);
        if self.plans[s].as_ref().is_none_or(|p| p.0 != key) && *spare > 0 {
            *spare -= 1;
            self.plans[s] = Some((key, plan::lay_out(w, s, &site)));
        }
        self.plans[s].as_ref().map(|p| &p.1)
    }
}

/// A town seen from too high to make out its buildings: its streets, roofs and
/// wall.
pub fn silhouette(painter: &Painter, plan: &Plan) {
    let street = Color32::from_rgb(196, 172, 128);
    let wide = (plan.bu * 0.5).max(1.0);
    for line in plan.lanes.iter().chain([&plan.road]) {
        painter.add(Shape::line(line.clone(), Stroke::new(wide, street)));
    }
    if let (Some(&from), Some(&to)) = (plan.rail.first(), plan.rail.last()) {
        painter.line_segment([from, to], Stroke::new((plan.bu * 0.3).max(1.0), Color32::from_rgb(56, 54, 58)));
    }
    let clip = painter.clip_rect();
    let roofs = [Color32::from_rgb(150, 76, 58), Color32::from_rgb(172, 130, 74), Color32::from_rgb(104, 98, 104)];
    let size = Vec2::new(plan.bu * 0.95, plan.bu * 0.7).max(Vec2::splat(1.2));
    for (i, house) in plan.houses.iter().enumerate().filter(|(_, h)| clip.contains(h.at)) {
        painter.rect_filled(eframe::egui::Rect::from_center_size(house.at, size), 0.0, roofs[i % 7 % 3]);
    }
    let stone = Color32::from_rgb(214, 208, 192);
    for &(at, _) in &plan.walls {
        painter.circle_filled(at, (plan.bu * 0.5).max(1.0), stone);
    }
    let church: Pos2 = plan.church.at;
    painter.rect_filled(eframe::egui::Rect::from_center_size(church, size * 1.8), 0.0, Color32::from_rgb(230, 224, 208));
}
