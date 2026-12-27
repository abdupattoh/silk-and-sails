//! Where things stand in a town: winding roads, a ring street, lanes from an
//! irregular square, a waterfront, and buildings fitted along them. The same
//! town is always laid out the same.

use crate::art::jitter;
use crate::assets;
use crate::sprites::SQUASH;
use eframe::egui::{Pos2, Rect, Vec2};
use sim_core::World;
use sim_core::map::Terrain;
use sim_core::config::{Look, Style};

/// Workers one drawn building stands for.
const HANDS_A_BUILDING: f64 = 14.0;
const MOST_BUILDINGS: usize = 5;
const MOST_HOUSES: usize = 3000;
/// Up to this many, every household has a house of its own to be seen. Past it
/// they crowd together, more to each roof.
const OWN_HOUSES: usize = 700;
/// The houses a wall goes round: the old town. The rest are suburbs outside it.
const WITHIN_WALLS: usize = 450;
/// Fields drawn for each tile a farm works, and the most for one town.
const FIELDS_A_TILE: f64 = 2.4;
const MOST_FIELDS: usize = 60;
/// The kind of tree that is only its stump.
pub const STUMP: u8 = 5;
/// Full days of felling that a tile of forest holds, for the picture only.
const DAYS_OF_TIMBER: f64 = 1000.0;
/// Towns of this many people have a wall, in the days of walls.
const WALLED: u32 = 700;
/// Points to a unit of the models, for each unit of the drawing.
const MODEL: f32 = 27.0;

/// A lord's seat or a large town of the timber age is walled.
pub fn walled(w: &World, s: usize) -> bool {
    w.config.style == Style::Timber && (w.settlements[s].population >= WALLED || w.lords.iter().any(|l| l.seat == s))
}

/// What a plan depends on. When it changes the town is laid out again.
#[derive(PartialEq)]
pub struct Key {
    town: usize,
    seed: u64,
    size: (i32, i32),
    houses: usize,
    buildings: Vec<usize>,
    hall: bool,
    civic: Vec<usize>,
    walled: bool,
    fields: Vec<usize>,
    woods: (i32, i32),
    period: usize,
}

/// A strip of farmland: its two long edges, point for point.
#[derive(Clone)]
pub struct Field {
    pub left: Vec<Pos2>,
    pub right: Vec<Pos2>,
}

impl Field {
    /// The line a share of the way across.
    pub fn across(&self, share: f32) -> Vec<Pos2> {
        self.left.iter().zip(&self.right).map(|(&a, &b)| a.lerp(b, share)).collect()
    }
}

/// One building or field. `at` is the middle of its footing.
#[derive(Clone, Copy)]
pub struct Plot {
    pub at: Pos2,
    pub w: f32,
    pub d: f32,
    /// Varies the style from its neighbours.
    pub seed: usize,
    /// Which way it is turned, as a picture heading.
    pub face: u8,
}

pub struct Plan {
    pub area: Rect,
    /// Points for each unit of the drawing.
    pub unit: f32,
    /// Points to a unit of the models.
    pub bu: f32,
    pub harbour: bool,
    /// The water's edge, from the top of the ground to the bottom.
    pub shore: Vec<Pos2>,
    /// The main road, left to right, and the lanes off it.
    pub road: Vec<Pos2>,
    pub lanes: Vec<Vec<Pos2>>,
    pub square: Vec<Pos2>,
    /// Where each pier meets the shore; it runs out to the right.
    pub piers: Vec<Pos2>,
    pub church: Plot,
    /// Where the parish buries its dead.
    pub yard_of_graves: Plot,
    pub hall: Option<Plot>,
    pub stores: Vec<Plot>,
    /// The finished works that are buildings, by their place among the works.
    pub civic: Vec<(usize, Plot)>,
    /// The buildings of each of the town's trades.
    pub sites: Vec<Vec<Plot>>,
    /// The fields of each trade that farms.
    pub fields: Vec<Vec<Field>>,
    /// The houses, the innermost first.
    pub houses: Vec<Plot>,
    /// Where each tree stands, its size and its kind.
    pub trees: Vec<(Pos2, f32, u8)>,
    /// Where idle carts stand.
    pub yard: Rect,
    /// Lengths of town wall with their headings, and the towers on it.
    pub walls: Vec<(Pos2, u8)>,
    pub towers: Vec<Pos2>,
}

pub fn buildings(w: &World, s: usize) -> Vec<usize> {
    w.settlements[s]
        .sites
        .iter()
        .enumerate()
        .map(|(k, _)| {
            // Where a trade is several workshops, each is one building.
            if w.config.labour.shop_hands > 0.0 {
                return 1;
            }
            let hands = if k < w.settlements[s].groups.len() { w.workers(s, k).min(w.places(s, k)) } else { 0.0 };
            ((hands / HANDS_A_BUILDING).ceil() as usize).clamp(1, MOST_BUILDINGS)
        })
        .collect()
}

/// Fields drawn for each of a town's trades: farms as far as the land they
/// work, which is what they can grow over what the land about gives.
pub fn fields(w: &World, s: usize) -> Vec<usize> {
    let town = &w.settlements[s];
    let mut tiles: Vec<f64> = town
        .sites
        .iter()
        .map(|site| {
            let r = &w.config.recipes[site.recipe];
            if !matches!(r.look, Look::Farm) || r.land.is_empty() {
                return 0.0;
            }
            // The best land is taken first.
            let mut kinds: Vec<(f64, f64)> = r.land.iter().map(|(t, &each)| (each, w.map.around(town.tile).filter(|x| x == t).count() as f64)).collect();
            kinds.sort_by(|a, b| b.0.total_cmp(&a.0));
            // Farms of one kind share the land between them.
            let grown: f64 = town.sites.iter().filter(|x| x.recipe == site.recipe).map(|x| x.capacity).sum();
            let (mut left, mut used) = (grown, 0.0);
            for (each, there) in kinds {
                let take = (left / each.max(1e-9)).min(there);
                used += take;
                left -= take * each;
            }
            used * site.capacity / grown.max(1e-9)
        })
        .collect();
    let total: f64 = tiles.iter().sum::<f64>() * FIELDS_A_TILE;
    let shrink = (MOST_FIELDS as f64 / total.max(1.0)).min(1.0);
    for t in &mut tiles {
        *t = (*t * FIELDS_A_TILE * shrink).round();
    }
    tiles.into_iter().map(|t| t as usize).collect()
}

/// The share of the ground about a town that is wooded, and the share of that
/// which its woodcutters have felled.
pub fn woods(w: &World, s: usize) -> (f32, f32) {
    let town = &w.settlements[s];
    let around = w.map.around(town.tile).count().max(1);
    let forest = w.map.around(town.tile).filter(|&t| t == Terrain::Forest).count();
    let felled: f64 = w
        .config
        .recipes
        .iter()
        .zip(&town.dug)
        .filter(|(r, _)| matches!(r.look, Look::Woodcutter))
        .map(|(r, &dug)| dug / (forest as f64 * r.land.get(&Terrain::Forest).copied().unwrap_or(1.0) * DAYS_OF_TIMBER).max(1.0))
        .sum();
    ((forest as f32 / around as f32).clamp(0.05, 0.85), (felled as f32).min(0.9))
}

/// Houses drawn, and how many real ones they stand for.
pub fn houses(w: &World, s: usize) -> (usize, usize) {
    let town = &w.settlements[s];
    let lived = (f64::from(town.population) / w.config.people.house_size).ceil() as usize;
    let standing = (town.houses.ceil() as usize).max(lived);
    (roofs(standing), standing)
}

/// How many roofs stand for this many households. A large town is drawn in
/// steps of a fiftieth, so that it is not laid out afresh for every new house.
fn roofs(standing: usize) -> usize {
    if standing <= 100 {
        return standing;
    }
    let n = if standing <= OWN_HOUSES { standing as f64 } else { OWN_HOUSES as f64 * (standing as f64 / OWN_HOUSES as f64).powf(0.45) };
    let step = (n / 50.0).floor().max(1.0);
    (((n / step).floor() * step) as usize).min(MOST_HOUSES)
}

/// The town's finished works that are buildings to be seen.
fn civic(w: &World, s: usize) -> Vec<usize> {
    let town = &w.settlements[s];
    (0..w.config.works.len()).filter(|&k| w.config.works[k].drawn.is_some() && town.works[k] >= 1.0).collect()
}

pub fn key(w: &World, s: usize, area: Rect) -> Key {
    Key {
        town: s,
        seed: w.config.seed,
        size: (area.width() as i32 / 8, area.height() as i32 / 8),
        houses: houses(w, s).0,
        buildings: buildings(w, s),
        hall: w.lords.iter().any(|l| l.seat == s),
        civic: civic(w, s),
        walled: walled(w, s),
        fields: fields(w, s),
        period: assets::of(w).0,
        woods: {
            let (share, cleared) = woods(w, s);
            ((share * 20.0) as i32, (cleared * 20.0) as i32)
        },
    }
}

/// The height at which a line running left to right passes `x`.
pub fn height_at(line: &[Pos2], x: f32) -> f32 {
    let k = line.iter().position(|p| p.x >= x).unwrap_or(line.len() - 1).max(1);
    let (a, b) = (line[k - 1], line[k]);
    a.y + (b.y - a.y) * ((x - a.x) / (b.x - a.x).max(1e-3)).clamp(0.0, 1.0)
}

/// A point a share of the way along a line, and the way it runs there.
pub fn along(line: &[Pos2], t: f32) -> (Pos2, Vec2) {
    let f = t.clamp(0.0, 1.0) * (line.len() - 1) as f32;
    let k = (f as usize).min(line.len() - 2);
    (line[k].lerp(line[k + 1], f - k as f32), (line[k + 1] - line[k]).normalized())
}

/// Builds houses on the frontages, nearest first, until there are `most`,
/// passing over any that lie inside `round`.
fn build<'a>(ground: &mut Ground, homes: &mut Vec<Plot>, fronts: &mut impl Iterator<Item = &'a (f32, Pos2, u8, Vec2)>, most: usize, round: &[Pos2], bu: f32, base: usize) {
    while homes.len() < most {
        let Some(&(_, spot, face, size)) = fronts.next() else { return };
        let r = Rect::from_center_size(spot - Vec2::new(0.0, size.y * 0.1), size * 0.94);
        if !inside_hull(round, spot) && ground.free(r) {
            ground.take(r);
            homes.push(Plot { at: spot, w: bu, d: 0.72 * bu, seed: base + 1000 + homes.len(), face });
        }
    }
}

fn curve(a: Pos2, bend: Pos2, b: Pos2) -> Vec<Pos2> {
    (0..=16).map(|i| {
        let t = i as f32 / 16.0;
        a.lerp(bend, t).lerp(bend.lerp(b, t), t)
    })
    .collect()
}

/// Ground taken, so that nothing is built on top of anything. What is taken is
/// kept by the square of ground it lies on, to be found quickly.
struct Ground {
    cell: f32,
    cols: usize,
    rows: usize,
    taken: Vec<Vec<Rect>>,
    /// Points along the ways, each with the room it needs.
    lines: Vec<Vec<(Pos2, f32)>>,
    bounds: Rect,
    shore: Vec<Pos2>,
}

impl Ground {
    fn new(bounds: Rect, shore: Vec<Pos2>, cell: f32) -> Ground {
        let cols = (bounds.width() / cell).ceil().max(1.0) as usize;
        let rows = (bounds.height() / cell).ceil().max(1.0) as usize;
        Ground { cell, cols, rows, taken: vec![Vec::new(); cols * rows], lines: vec![Vec::new(); cols * rows], bounds, shore }
    }

    /// The squares a rectangle lies on, those off the edge counted as the edge.
    fn squares(&self, r: Rect) -> impl Iterator<Item = usize> + use<> {
        let at = |v: f32, from: f32, n: usize| (((v - from) / self.cell).max(0.0) as usize).min(n - 1);
        let (x0, x1) = (at(r.left(), self.bounds.left(), self.cols), at(r.right(), self.bounds.left(), self.cols));
        let (y0, y1) = (at(r.top(), self.bounds.top(), self.rows), at(r.bottom(), self.bounds.top(), self.rows));
        let cols = self.cols;
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| y * cols + x))
    }

    fn shore_x(&self, y: f32) -> f32 {
        let k = self.shore.iter().position(|p| p.y >= y).unwrap_or(self.shore.len() - 1).max(1);
        let (a, b) = (self.shore[k - 1], self.shore[k]);
        a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y).max(1e-3)).clamp(0.0, 1.0)
    }

    /// The ground a thing of this footing takes.
    fn footprint(at: Pos2, w: f32, d: f32) -> Rect {
        Rect::from_min_max(at - Vec2::new(w * 0.5, d * 0.6), at + Vec2::new(w * 0.5, d * 0.4))
    }

    fn take(&mut self, r: Rect) {
        for k in self.squares(r) {
            self.taken[k].push(r);
        }
    }

    fn built_on(&self, p: Pos2) -> bool {
        self.squares(Rect::from_min_max(p, p)).any(|k| self.taken[k].iter().any(|t| t.contains(p)))
    }

    /// Whether a way passes within `room` of a point, beyond its own width.
    fn way_near(&self, p: Pos2, room: f32) -> bool {
        self.squares(Rect::from_center_size(p, Vec2::splat(room * 2.0))).any(|k| self.lines[k].iter().any(|&(q, half)| q.distance(p) < half + room))
    }

    fn free(&self, r: Rect) -> bool {
        self.bounds.contains_rect(r)
            && r.right() < self.shore_x(r.top()).min(self.shore_x(r.bottom())) - 2.0
            && self.squares(r).all(|k| {
                !self.taken[k].iter().any(|t| t.intersects(r)) && !self.lines[k].iter().any(|&(p, half)| r.expand(half).contains(p))
            })
    }

    /// The free spot nearest to `near`, searching outward. Where the town is
    /// too full, smaller and then crowded in.
    fn place(&mut self, near: Pos2, w: f32, d: f32, seed: usize) -> Plot {
        for shrink in [1.0, 0.82, 0.66] {
            let (w, d) = (w * shrink, d * shrink);
            for i in 0..900 {
                let turn = i as f32 * 2.399 + jitter(seed, 51) * 6.3;
                let out = (i as f32).sqrt() * 9.0 * w.max(30.0) / 60.0;
                let at = near + Vec2::new(turn.cos() * out, turn.sin() * out * 0.75);
                let r = Ground::footprint(at, w, d);
                if self.free(r) {
                    self.take(r);
                    return Plot { at, w, d, seed, face: 3 };
                }
            }
        }
        let at = self.bounds.clamp(near);
        Plot { at, w: w * 0.66, d: d * 0.66, seed, face: 3 }
    }

    fn keep_clear(&mut self, line: &[Pos2], half: f32) {
        for pair in line.windows(2) {
            let n = (pair[0].distance(pair[1]) / 5.0).ceil().max(1.0) as usize;
            for i in 0..=n {
                let p = pair[0].lerp(pair[1], i as f32 / n as f32);
                // Wide enough to be found by a wall looking for a gate.
                for k in self.squares(Rect::from_center_size(p, Vec2::splat((half + self.cell * 0.5) * 2.0))) {
                    self.lines[k].push((p, half));
                }
            }
        }
    }
}

impl Plan {
    /// The same town seen closer: `zoom` times the size, moved by `by`.
    pub fn viewed(&self, zoom: f32, by: Vec2) -> Plan {
        let origin = self.area.min;
        let move_to = |p: Pos2| origin + (p - origin) * zoom + by;
        let line = |l: &[Pos2]| l.iter().map(|&p| move_to(p)).collect::<Vec<_>>();
        let rect = |r: Rect| Rect::from_min_max(move_to(r.min), move_to(r.max));
        let plot = |p: &Plot| Plot { at: move_to(p.at), w: p.w * zoom, d: p.d * zoom, ..*p };
        Plan {
            area: rect(self.area),
            unit: self.unit * zoom,
            bu: self.bu * zoom,
            harbour: self.harbour,
            shore: line(&self.shore),
            road: line(&self.road),
            lanes: self.lanes.iter().map(|l| line(l)).collect(),
            square: line(&self.square),
            piers: line(&self.piers),
            church: plot(&self.church),
            yard_of_graves: plot(&self.yard_of_graves),
            hall: self.hall.as_ref().map(plot),
            stores: self.stores.iter().map(plot).collect(),
            civic: self.civic.iter().map(|(k, p)| (*k, plot(p))).collect(),
            sites: self.sites.iter().map(|s| s.iter().map(plot).collect()).collect(),
            houses: self.houses.iter().map(plot).collect(),
            fields: self.fields.iter().map(|f| f.iter().map(|q| Field { left: line(&q.left), right: line(&q.right) }).collect()).collect(),
            trees: self.trees.iter().map(|&(p, s, k)| (move_to(p), s * zoom, k)).collect(),
            yard: rect(self.yard),
            walls: self.walls.iter().map(|&(p, k)| (move_to(p), k)).collect(),
            towers: line(&self.towers),
        }
    }
}

/// The heading of a house whose street lies the way `to` points from it on the
/// screen, and the ground it covers there.
fn facing(to: Vec2) -> (u8, Vec2) {
    // On the ground, with up the screen as north.
    let (x, y) = (to.x, -to.y / SQUASH);
    let mut turn = x.atan2(-y).to_degrees();
    // Better its front than its back.
    if turn > 101.0 {
        turn -= 180.0;
    } else if turn < -79.0 {
        turn += 180.0;
    }
    let k = ((turn / 22.5).round() as i32 + 3).clamp(0, 7);
    let a = ((k - 3) as f32 * 22.5).to_radians();
    let size = Vec2::new(a.cos().abs() + 0.72 * a.sin().abs(), (a.sin().abs() + 0.72 * a.cos().abs()) * SQUASH);
    (k as u8, size)
}

/// Whether a point lies inside a shape made by `hull`.
fn inside_hull(round: &[Pos2], p: Pos2) -> bool {
    round.len() > 2
        && (0..round.len()).all(|k| {
            let (a, b) = (round[k], round[(k + 1) % round.len()]);
            (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) >= 0.0
        })
}

/// The corners of the smallest shape without dents that holds every point.
pub fn hull(mut points: Vec<Pos2>) -> Vec<Pos2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let turns = |o: Pos2, a: Pos2, b: Pos2| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut out: Vec<Pos2> = Vec::new();
    for half in 0..2 {
        let start = out.len();
        for i in 0..points.len() {
            let p = if half == 0 { points[i] } else { points[points.len() - 1 - i] };
            while out.len() >= start + 2 && turns(out[out.len() - 2], out[out.len() - 1], p) <= 0.0 {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
    }
    out
}

/// Lays a town out. One with many houses takes more ground and is drawn
/// smaller to fit, to be looked at closer.
pub fn lay_out(w: &World, s: usize, view: Rect) -> Plan {
    let n = houses(w, s).0 as f32;
    // As before up to a couple of hundred houses, then wider for the suburbs.
    let grown = (n / 70.0).sqrt().min(1.7).max((n / 190.0).sqrt()).clamp(1.0, 4.0);
    let large = Rect::from_min_size(view.min, view.size() * grown);
    let unit = (view.width() / 900.0)
        .min(view.height() / 620.0)
        .max((view.width() * view.height() / (900.0 * 620.0)).sqrt() * 0.85);
    let plan = lay(w, s, large, unit);
    plan.viewed(1.0 / grown, Vec2::ZERO)
}

fn lay(w: &World, s: usize, area: Rect, unit: f32) -> Plan {
    let fields_of = fields(w, s);
    let town = &w.settlements[s];
    let bu = MODEL * unit;
    let base = (w.config.seed as usize).wrapping_mul(131).wrapping_add(town.tile * 7);
    let luck = |k: usize, salt: u32| jitter(base.wrapping_add(k), salt);
    let at = |x: f32, y: f32| area.min + Vec2::new(x * area.width(), y * area.height());
    let harbour = town.harbour;

    // The water's edge wanders; inland it is far off to the right.
    let edge = if harbour { 0.83 } else { 1.3 };
    let shore: Vec<Pos2> = (0..=24)
        .map(|i| {
            let y = -0.02 + 1.04 * i as f32 / 24.0;
            let sway = (i as f32 * 0.35 + luck(0, 1) * 6.0).sin() * 0.028 + (i as f32 * 0.9 + luck(1, 2) * 6.0).sin() * 0.008;
            at(edge + sway, y)
        })
        .collect();
    let wanted = houses(w, s).0;
    let mut ground = Ground::new(Rect::from_min_max(at(0.005, 0.09), at(0.995, 0.975)), shore.clone(), 1.5 * bu);
    // The middle of a great town is no larger than that of a lesser one.
    let core = (1.7 * (900.0 * unit) / area.width()).min(1.0);
    let right = if harbour { edge - 0.03 } else { 1.0 };

    // The main road winds across.
    let (phase, other) = (luck(1, 3) * 6.3, luck(2, 3) * 6.3);
    let road_y = |x: f32| 0.55 + (x * 4.6 + phase).sin() * 0.055 + (x * 11.0 + other).sin() * 0.016;
    let end = ground.shore_x(at(0.0, road_y(right)).y) - 12.0 * unit;
    let road: Vec<Pos2> = (0..=48)
        .map(|i| {
            let x = -0.03 + ((end - area.left()) / area.width() + 0.03) * i as f32 / 48.0;
            at(x, road_y(x))
        })
        .collect();

    // An irregular square below the road, a ring street about the middle and
    // lanes running out from the square.
    let heart = at(0.42 * right, road_y(0.42 * right) + 0.115);
    let (rx, ry) = (0.095 * right * area.width() * core, 0.07 * area.height() * core);
    let square: Vec<Pos2> = (0..11)
        .map(|i| {
            let turn = i as f32 / 11.0 * std::f32::consts::TAU;
            heart + Vec2::new(turn.cos() * rx, turn.sin() * ry) * (0.82 + 0.34 * luck(i, 7))
        })
        .collect();
    let middle = at(0.43 * right, 0.55);
    let ring = |big: f32, from: f32, to: f32| -> Vec<Pos2> {
        (0..=56)
            .map(|i| {
                let a = from + (to - from) * i as f32 / 56.0;
                let rough = 1.0 + 0.1 * (a * 3.0 + phase).sin() + 0.07 * (a * 5.0 + other).sin();
                middle + Vec2::new(a.cos() * 0.24 * right * area.width(), a.sin() * 0.26 * area.height()) * rough * big * core
            })
            .collect()
    };
    let mut lanes = vec![ring(1.0, 0.0, std::f32::consts::TAU)];
    if wanted > 110 {
        lanes.push(ring(1.45, 0.6, 2.6));
        lanes.push(ring(1.45, 3.4, 5.9));
    }
    for (k, angle) in [-2.55_f32, -1.75, -0.8, 0.45, 1.65, 2.7].into_iter().enumerate() {
        let a = angle + (luck(k, 4) - 0.5) * 0.35;
        let dir = Vec2::new(a.cos() * right * area.width(), a.sin() * area.height());
        let from = heart + Vec2::new(a.cos() * rx, a.sin() * ry) * 0.9;
        let to = from + dir * (0.27 + 0.14 * luck(k, 5));
        let bend = from.lerp(to, 0.5) + (to - from).rot90() * (luck(k, 6) - 0.5) * 0.45;
        lanes.push(curve(from, bend, Pos2::new(to.x.min(at(right - 0.02, 0.0).x), to.y)));
    }
    // Suburbs: rings further and further out, as many as the houses need, cut
    // off where they meet the water or the edge of the ground.
    let suburbs = lanes.len();
    if wanted > 250 {
        let inside = Rect::from_min_max(at(0.02, 0.12), at(0.98, 0.95));
        let mut room = 0.0;
        for k in 0..40 {
            // Each ring stands a few houses' depth outside the last.
            let big = 1.45 + (k as f32 + 1.0) * 3.4 * bu / (0.25 * area.height() * core);
            let line = ring(big, 0.0, std::f32::consts::TAU * 1.0);
            let mut run: Vec<Pos2> = Vec::new();
            for (i, &p) in line.iter().enumerate() {
                let dry = inside.contains(p) && p.x < ground.shore_x(p.y) - 14.0 * unit;
                if dry {
                    run.push(p);
                }
                if (!dry || i + 1 == line.len()) && !run.is_empty() {
                    if run.len() > 2 {
                        room += run.windows(2).map(|q| q[0].distance(q[1])).sum::<f32>();
                        lanes.push(std::mem::take(&mut run));
                    }
                    run.clear();
                }
            }
            // Four houses abreast to each length, and some to spare.
            if room * 4.0 / (1.1 * bu) > wanted as f32 * 1.6 {
                break;
            }
        }
        // Ways out to them.
        for k in 0..10 {
            let a = k as f32 / 10.0 * std::f32::consts::TAU + luck(k, 41) * 0.3;
            let dir = Vec2::new(a.cos() * right * area.width(), a.sin() * area.height());
            let from = heart + Vec2::new(a.cos() * rx, a.sin() * ry) * 2.5;
            let mut to = from + dir * 0.5;
            to = inside.clamp(to);
            to.x = to.x.min(ground.shore_x(to.y) - 14.0 * unit);
            lanes.push(curve(from, from.lerp(to, 0.5) + (to - from).rot90() * (luck(k, 42) - 0.5) * 0.2, to));
        }
    }
    ground.keep_clear(&road, 9.0 * unit);
    for lane in &lanes {
        ground.keep_clear(lane, 5.5 * unit);
    }
    ground.take(Rect::from_points(&square).shrink(6.0 * unit));
    let yard = Rect::from_min_max(at(0.73 * right, road_y(0.8 * right) + 0.035), at(0.94 * right, road_y(0.8 * right) + 0.13));
    ground.take(yard);

    let piers: Vec<Pos2> = if harbour {
        [0.34, 0.6, 0.8].iter().map(|&y| {
            let y = at(0.0, y).y;
            Pos2::new(ground.shore_x(y), y)
        })
        .collect()
    } else {
        Vec::new()
    };

    let church = ground.place(Pos2::new(heart.x - 1.2 * bu, heart.y - ry - 1.6 * bu), 2.0 * bu, 0.95 * bu, base + 1);
    let graves = ground.place(church.at + Vec2::new(-2.2 * bu, 0.2 * bu), 2.2 * bu, 1.3 * bu, base + 2);
    let hall = w.lords.iter().any(|l| l.seat == s).then(|| ground.place(Pos2::new(heart.x + 2.2 * bu, heart.y - ry - 1.8 * bu), 2.1 * bu, 0.9 * bu, base + 2));
    // Stores by the water, or by the square where there is none.
    let stores: Vec<Plot> = (0..w.config.stores.len())
        .map(|k| {
            let near = if harbour {
                at(right - 0.06, 0.42 + 0.2 * k as f32)
            } else {
                at(0.62 + 0.11 * k as f32, road_y(0.66) - 0.08)
            };
            ground.place(near, 1.6 * bu, 0.95 * bu, base + 10 + k)
        })
        .collect();

    // What the town has built for itself: holy houses by the square and beyond,
    // inns on the road, warehouses by the water.
    let civic: Vec<(usize, Plot)> = civic(w, s)
        .into_iter()
        .enumerate()
        .map(|(n, k)| {
            let work = &w.config.works[k];
            let big = work.drawn_size.unwrap_or(1.0);
            let step = n as f32;
            let near = match work.drawn.as_deref() {
                Some("warehouse") if harbour => at(right - 0.07, 0.3 + 0.12 * step % 0.6),
                Some("warehouse") => at(0.55 + 0.05 * step, road_y(0.55) + 0.1),
                Some("townhouse") => Pos2::new(heart.x + rx + bu, heart.y - 0.5 * bu),
                _ => heart + Vec2::new(-rx - (1.0 + step * 0.7) * bu, ry + step * 0.4 * bu),
            };
            (k, ground.place(near, 1.6 * big * bu, 0.95 * big * bu, base + 40 + k))
        })
        .collect();

    // Each trade keeps to the kind of ground it needs, its buildings apart.
    let counts = buildings(w, s);
    let sites: Vec<Vec<Plot>> = town
        .sites
        .iter()
        .enumerate()
        .map(|(k, site)| {
            let look = w.config.recipes[site.recipe].look;
            (0..counts[k])
                .map(|i| {
                    // The trade's workshops go to different spots.
                    let nth = town.sites[..k].iter().filter(|x| x.recipe == site.recipe).count();
                    let pick = i + nth + (luck(site.recipe, 8) * 4.0) as usize;
                    let spots: &[(f32, f32)] = match look {
                        Look::Farm => &[(0.11, 0.87), (0.52, 0.92), (0.14, 0.18), (0.86, 0.90), (0.66, 0.15), (0.31, 0.93)],
                        Look::Pasture => &[(0.80, 0.16), (0.10, 0.70), (0.36, 0.14), (0.90, 0.80)],
                        Look::Woodcutter | Look::Trapper => &[(0.92, 0.15), (0.05, 0.40), (0.78, 0.12), (0.05, 0.15)],
                        Look::Mine => &[(0.06, 0.14), (0.24, 0.12), (0.06, 0.34)],
                        Look::Fishery | Look::Saltpan => &[(0.95, 0.24), (0.95, 0.90), (0.95, 0.12), (0.92, 0.70)],
                        Look::Furnace => &[(0.12, 0.34), (0.72, 0.22), (0.07, 0.56)],
                        Look::Bakery => &[(0.22, 0.47), (0.58, 0.72), (0.14, 0.70), (0.55, 0.38), (0.70, 0.47)],
                        _ => &[(0.66, 0.45), (0.16, 0.45), (0.56, 0.84), (0.44, 0.26), (0.27, 0.80)],
                    };
                    let (x, y) = spots[pick % spots.len()];
                    let near = at(x * right.min(1.0), y);
                    let (bw, bd) = match look {
                        Look::Farm => (1.5, 0.9),
                        Look::Saltpan | Look::Pasture => (2.3, 1.45),
                        Look::Mine => (2.0, 1.0),
                        _ => (1.55, 0.85),
                    };
                    // A workshop with room for more is drawn larger.
                    let big = if w.config.labour.shop_hands > 0.0 {
                        ((w.places(s, k) / w.config.labour.shop_hands).sqrt() as f32).clamp(0.85, 1.2)
                    } else {
                        1.0
                    };
                    ground.place(near, bw * big * bu, bd * big * bu, base + 100 + site.recipe * 10 + nth * 3 + i)
                })
                .collect()
        })
        .collect();

    // Houses line the ways, turned to face them, filling out from the square.
    let mut fronts: Vec<(f32, Pos2, u8, Vec2)> = Vec::new();
    for (l, line) in std::iter::once(&road).chain(&lanes).enumerate() {
        let half = if l == 0 { 9.0 } else { 5.5 } * unit;
        for pair in line.windows(2) {
            let n = (pair[0].distance(pair[1]) / (4.0 * unit)).ceil().max(1.0) as usize;
            let normal = (pair[1] - pair[0]).normalized().rot90();
            for i in 0..n {
                let p = pair[0].lerp(pair[1], i as f32 / n as f32);
                // Two rows deep either side.
                for (side, back) in [(1.0, 0.0), (-1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let to = -normal * side;
                    let (face, size) = facing(to);
                    let size = size * bu;
                    let clear = half + 1.5 * unit + size.x * 0.5 * normal.x.abs() + size.y * 0.5 * normal.y.abs();
                    let spot = p - to * (clear + back * (size.y + 0.25 * bu));
                    let far = Vec2::new(spot.x - heart.x, (spot.y - heart.y) * 1.5).length();
                    fronts.push((far + back * 2.0 * bu, spot, face, size));
                }
            }
        }
    }
    fronts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut homes: Vec<Plot> = Vec::new();
    let mut next = fronts.iter();
    // The old town first, the wall round it, and the rest outside.
    let old = if walled(w, s) { wanted.min(WITHIN_WALLS) } else { wanted };
    build(&mut ground, &mut homes, &mut next, old, &[], bu, base);
    while homes.len() < old {
        let n = homes.len();
        let near = at(0.1 + 0.65 * luck(n, 13) * right, 0.2 + 0.7 * luck(n, 14));
        homes.push(ground.place(near, bu, 0.6 * bu, base + 3000 + n));
    }

    // A wall about a seat or a great town, open wherever a way runs through it.
    let mut walls = Vec::new();
    let mut towers: Vec<Pos2> = Vec::new();
    let mut round = Vec::new();
    if walled(w, s) {
        let mut corners = Vec::new();
        for plot in homes.iter().chain([&church, &graves]) {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                corners.push(plot.at + Vec2::new(a.cos() * 1.15, a.sin() * 0.85) * bu);
            }
        }
        let inside = Rect::from_min_max(at(0.02, 0.14), at(right - 0.01, 0.955));
        round = hull(corners.into_iter().map(|p| inside.clamp(p)).collect());
        let gate = |p: Pos2, ground: &Ground| ground.way_near(p, 0.45 * bu);
        for k in 0..round.len() {
            let (a, b) = (round[k], round[(k + 1) % round.len()]);
            if a.distance(b) < 1.0 {
                continue;
            }
            let angle = (-(b.y - a.y) / SQUASH).atan2(b.x - a.x);
            let heading = ((angle / std::f32::consts::PI * 8.0).round() as i32).rem_euclid(8) as u8;
            // A length of wall running up the screen looks shorter.
            let step = 0.92 * bu * angle.cos().hypot(SQUASH * angle.sin());
            let n = (a.distance(b) / step).ceil().max(1.0) as usize;
            let mut was_open = false;
            for i in 0..n {
                let mid = a.lerp(b, (i as f32 + 0.5) / n as f32);
                let open = gate(mid, &ground) || ground.built_on(mid);
                if !open {
                    walls.push((mid, heading));
                }
                // Towers at the corners and either side of a gate.
                let here = a.lerp(b, i as f32 / n as f32);
                let wanted = i == 0 || open != was_open || i % 7 == 0;
                if wanted && !gate(here, &ground) && towers.iter().all(|t| t.distance(here) > 1.4 * bu) {
                    towers.push(here);
                }
                was_open = open;
            }
        }
        for &(mid, _) in &walls {
            ground.take(Rect::from_center_size(mid, Vec2::splat(0.5 * bu)));
        }
    }

    build(&mut ground, &mut homes, &mut next, wanted, &round, bu, base);
    while homes.len() < wanted {
        let n = homes.len();
        let near = at(0.05 + 0.85 * luck(n, 13) * right, 0.15 + 0.78 * luck(n, 14));
        homes.push(ground.place(near, bu, 0.6 * bu, base + 3000 + n));
    }

    // Suburban ways go only as far as there are houses along them.
    if lanes.len() > suburbs {
        let square_of = |p: Pos2| ((p.x / (2.0 * bu)).floor() as i32, (p.y / (2.0 * bu)).floor() as i32);
        let lived: std::collections::HashSet<(i32, i32)> = homes.iter().map(|h| square_of(h.at)).collect();
        let near = |p: Pos2| {
            let (x, y) = square_of(p);
            (-1..=1).any(|i| (-1..=1).any(|j| lived.contains(&(x + i, y + j))))
        };
        for lane in lanes.split_off(suburbs) {
            let mut run = Vec::new();
            for (i, &p) in lane.iter().enumerate() {
                let kept = near(p);
                if kept {
                    run.push(p);
                }
                if !kept || i + 1 == lane.len() {
                    if run.len() > 2 {
                        lanes.push(std::mem::take(&mut run));
                    }
                    run.clear();
                }
            }
        }
    }

    // Fields spread outwards from each farm, as far as the land allows: strips
    // that follow the lie of the land, straighter as the centuries pass.
    let shape = assets::of(w).1.fields;
    let want = fields_of;
    let mut fields: Vec<Vec<Field>> = vec![Vec::new(); want.len()];
    let mut full = vec![false; want.len()];
    // Strips lie alike across a town, and bend together like contours.
    let lie = (luck(0, 35) - 0.5) * 1.8 * (shape.bend * 3.0).min(1.0);
    let (turn_x, turn_y) = (luck(0, 36) * 6.3, luck(0, 37) * 6.3);
    let slope = |p: Pos2| {
        let q = (p - area.min) / bu;
        lie + shape.bend * ((q.x / 3.4 + turn_x).sin() * 0.7 + (q.y / 2.6 + turn_y).sin() * 0.6)
    };
    const HALF: usize = 6;
    let most = want.iter().copied().max().unwrap_or(0);
    // Turn and turn about, so that no farm takes all the near ground.
    for n in 0..most {
        for k in 0..want.len() {
            let Some(yard_of) = sites[k].first().filter(|_| n < want[k] && !full[k]) else { continue };
            let seed = base + 5000 + k * 97 + n;
            let vary = |salt: u32| 1.0 + shape.uneven * (luck(seed, salt) - 0.5) * 1.4;
            let (length, width) = (shape.length * vary(31) * bu, shape.width * vary(30) * bu);
            let step = length / (2 * HALF) as f32;
            let room = |p: Pos2, ground: &Ground| ground.free(Rect::from_center_size(p, Vec2::splat(width * 0.8)));
            let found = (0..360).find_map(|i| {
                let turn = i as f32 * 2.399 + luck(seed, 32) * 6.3;
                let out = (i as f32).sqrt() * 0.5 * bu;
                let mid = yard_of.at + Vec2::new(turn.cos() * out, turn.sin() * out * 0.72);
                if !room(mid, &ground) {
                    return None;
                }
                // Out from the middle each way, until something is in the road.
                let reach = |sign: f32| {
                    let mut p = mid;
                    let mut line = Vec::new();
                    for _ in 0..HALF {
                        let a = slope(p);
                        p += Vec2::new(a.cos(), a.sin() * 0.8) * step * sign;
                        if !room(p, &ground) {
                            break;
                        }
                        line.push(p);
                    }
                    line
                };
                let (back, on) = (reach(-1.0), reach(1.0));
                (back.len() + on.len() >= HALF + 2).then(|| back.into_iter().rev().chain([mid]).chain(on).collect::<Vec<_>>())
            });
            let Some(spine) = found else {
                full[k] = true;
                continue;
            };
            let (mut left, mut right) = (Vec::new(), Vec::new());
            for (i, &p) in spine.iter().enumerate() {
                let along = spine[(i + 1).min(spine.len() - 1)] - spine[i.saturating_sub(1)];
                let normal = along.normalized().rot90();
                // Wider here, narrower there, and never ending square.
                let swell = 1.0 + shape.uneven * ((i as f32 * 0.7 + luck(seed, 33) * 6.3).sin() * 0.3 + (luck(seed + i, 34) - 0.5) * 0.3);
                let half = width * 0.46 * swell;
                left.push(p - normal * half);
                right.push(p + normal * half);
                ground.take(Rect::from_center_size(p, Vec2::splat(width * 0.75)));
            }
            fields[k].push(Field { left, right });
        }
    }

    // Woods as thick as the forest land about the town, with stumps where its
    // woodcutters have been.
    let (share, cleared) = woods(w, s);
    let step = 0.62 * bu * (area.width() / (900.0 * unit) / 1.7).max(1.0).powf(0.7);
    let (cols, rows) = ((area.width() / step) as usize, (area.height() / step) as usize);
    let patch = |x: f32, y: f32| {
        // Smooth patches a few trees across.
        let (xi, yi) = (x.floor(), y.floor());
        let (fx, fy) = (x - xi, y - yi);
        let at = |dx: f32, dy: f32| jitter(((xi + dx) as usize * 57 + (yi + dy) as usize) + base, 19);
        let top = at(0.0, 0.0) + (at(1.0, 0.0) - at(0.0, 0.0)) * fx;
        let low = at(0.0, 1.0) + (at(1.0, 1.0) - at(0.0, 1.0)) * fx;
        top + (low - top) * fy
    };
    let mut open: Vec<(f32, Pos2, usize)> = Vec::new();
    for i in 0..cols * rows {
        let p = area.min
            + Vec2::new((i % cols) as f32 + luck(i, 15), (i / cols) as f32 + luck(i, 16)) * step;
        if !ground.free(Rect::from_center_size(p - Vec2::new(0.0, 0.2 * bu), Vec2::new(1.0, 0.8) * bu)) {
            continue;
        }
        let out = Vec2::new((p.x - heart.x) / area.width(), (p.y - heart.y) / area.height()).length();
        let score = patch(p.x / (3.5 * bu), p.y / (3.5 * bu)) + 1.1 * out;
        open.push((score, p, i));
    }
    open.sort_by(|a, b| b.0.total_cmp(&a.0));
    let wooded = ((open.len() as f32 * share) as usize).min(open.len());
    // Felling starts nearest the woodcutters, or else nearest the town.
    let from = town
        .sites
        .iter()
        .zip(&sites)
        .find(|(site, _)| matches!(w.config.recipes[site.recipe].look, Look::Woodcutter))
        .and_then(|(_, plots)| plots.first())
        .map_or(heart, |p| p.at);
    let mut near: Vec<usize> = (0..wooded).collect();
    near.sort_by(|&a, &b| open[a].1.distance(from).total_cmp(&open[b].1.distance(from)));
    let mut felled = vec![false; wooded];
    for &k in near.iter().take((wooded as f32 * cleared) as usize) {
        felled[k] = true;
    }
    let mut trees = Vec::new();
    for (n, &(_, p, i)) in open.iter().enumerate() {
        // Firs keep to their own corners of the country.
        let fir = patch(p.x / (5.0 * bu) + 17.0, p.y / (5.0 * bu) + 9.0) < 0.42;
        let kind = if fir { 3 + (i % 2) as u8 } else { (i % 3) as u8 };
        let size = (0.8 + 0.45 * luck(i, 17)) * bu;
        if n < wooded {
            if !felled[n] {
                trees.push((p, size, kind));
            } else if luck(i, 18) < 0.45 {
                trees.push((p, size, STUMP));
            }
        } else if luck(i, 18) < 0.025 {
            trees.push((p, size, kind));
        }
    }

    Plan { area, unit, bu, harbour, shore, road, lanes, square, piers, church, yard_of_graves: graves, hall, stores, civic, sites, fields, houses: homes, trees, yard, walls, towers }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::config::Config;

    #[test]
    fn a_great_town_has_room_for_its_houses_and_its_old_wall() {
        let mut w = World::new(Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap());
        let view = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        for people in [600, 3_500, 20_000, 200_000] {
            for t in 0..w.settlements.len() {
                w.settlements[t].population = people;
                w.settlements[t].houses = f64::from(people) / w.config.people.house_size;
                let t0 = std::time::Instant::now();
                let plan = lay_out(&w, t, view);
                let took = t0.elapsed();
                assert_eq!(plan.houses.len(), houses(&w, t).0);
                // Few are crowded on top of one another for want of room.
                let mut spots: Vec<(i32, i32)> = plan.houses.iter().map(|h| ((h.at.x * 4.0) as i32, (h.at.y * 4.0) as i32)).collect();
                spots.sort_unstable();
                spots.dedup();
                assert!(spots.len() * 100 >= plan.houses.len() * 98, "{people} in town {t}: {} spots for {}", spots.len(), plan.houses.len());
                if t < 3 {
                    println!("{people} people, town {t}: {} houses, {} trees, {} lanes, {took:?}", plan.houses.len(), plan.trees.len(), plan.lanes.len());
                }
            }
        }
    }
}
