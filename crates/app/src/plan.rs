//! Where things stand in a town: winding roads, a ring street, lanes from an
//! irregular square, a waterfront, and buildings fitted along them. The same
//! town is always laid out the same.

use crate::art::jitter;
use crate::assets;
use crate::sprites::SQUASH;
use crate::street::Net;
use eframe::egui::{Pos2, Rect, Vec2};
use sim_core::World;
use sim_core::map::Terrain;
use sim_core::config::{Look, Style};

/// Workers one drawn building stands for.
const HANDS_A_BUILDING: f64 = 14.0;
const MOST_BUILDINGS: usize = 5;
const MOST_HOUSES: usize = 5000;
/// Up to this many, every household has a house of its own to be seen. Past it
/// they crowd together, more to each roof.
const OWN_HOUSES: usize = 1500;
/// The houses a wall goes round: the old town. The rest are suburbs outside it.
const WITHIN_WALLS: usize = 1200;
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

/// A lord's seat or a large town of the timber age is walled, and so is one
/// that was large once: walls outlast the people who built them. `peak` is the
/// most people the town has been seen to hold.
pub fn walled(w: &World, s: usize, peak: u32) -> bool {
    w.config.style == Style::Timber && (w.settlements[s].population.max(peak) >= WALLED || w.lords.iter().any(|l| l.seat == s))
}

/// Where a town stands in the country: what its plan is fitted to. Distances
/// are in the plan's own points, from the middle of the town.
pub struct Site<'a> {
    /// The way to the water the town looks on, if any.
    pub water: Option<Vec2>,
    /// Whether a spot is under water.
    pub wet: &'a dyn Fn(Vec2) -> bool,
    /// The ways out to other places, and how busy each is, from 0 to 1.
    pub gates: Vec<(Vec2, f32)>,
    /// The most people the town has been seen to hold.
    pub peak: u32,
    /// Its people who live out on the farmsteads, and so need no house here.
    pub afield: f64,
}

/// Points of a plan to the side of a tile of the map.
pub fn points_a_tile(w: &World) -> f32 {
    w.config.map.km_per_tile as f32 * 1000.0 / crate::METRES_PER_UNIT * MODEL
}

/// What a plan depends on. When it changes the town is laid out again.
#[derive(PartialEq)]
pub struct Key {
    town: usize,
    seed: u64,
    water: (i32, i32),
    gates: Vec<(i32, i32, i32)>,
    houses: usize,
    buildings: Vec<usize>,
    hall: bool,
    civic: Vec<usize>,
    walled: bool,
    port: u8,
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
    /// The way to the water, of length one.
    pub seaward: Vec2,
    /// The middle of the town.
    pub heart: Pos2,
    /// The main road, left to right, and the lanes off it.
    pub road: Vec<Pos2>,
    pub lanes: Vec<Vec<Pos2>>,
    pub square: Vec<Pos2>,
    /// Where each pier meets the shore; it runs out towards the water.
    pub piers: Vec<Pos2>,
    /// What the waterfront has come to: a landing on the beach, a walled
    /// quay, or a great port.
    pub port: u8,
    /// The line of the waterfront, and the breakwater of a great port.
    pub shore: Vec<Pos2>,
    /// Open water where boats ride while they wait: by the piers first, then
    /// out in the roads.
    pub waiting: Vec<Pos2>,
    pub mole: Vec<Pos2>,
    /// Counting houses along a great port's quay.
    pub kontors: Vec<Plot>,
    /// The weigh house, or later the corn exchange, at the head of the square,
    /// and the inn where the busiest road comes into it.
    pub public: Option<Plot>,
    /// Where goods landed or to be shipped are housed: carts come this far and
    /// no further, porters do the rest.
    pub shed: Option<Plot>,
    pub inn: Option<Plot>,
    /// Where the railway runs in, in a country that has one.
    pub rail: Vec<Pos2>,
    /// Where stalls may stand in the market, the best places first.
    pub stalls: Vec<Pos2>,
    pub net: Net,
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
    /// Fenced ground behind some houses: the house, then the corners, the
    /// first two along its back wall.
    pub yards: Vec<(usize, [Pos2; 4])>,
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

/// Houses drawn in the town itself: one for each real household that lives in
/// it, until they are so many that they must crowd. `afield` is how many of its
/// people live on the farmsteads instead.
pub fn houses(w: &World, s: usize, afield: f64) -> usize {
    let town = &w.settlements[s];
    let lived = (f64::from(town.population) / w.config.people.house_size).ceil();
    let standing = town.houses.ceil().max(lived);
    let inside = 1.0 - (afield / f64::from(town.population).max(1.0)).clamp(0.0, 0.9);
    roofs((standing * inside * crate::real::each(&w.config)).round() as usize)
}

/// How many roofs stand for this many households. A large town is drawn in
/// steps of a fiftieth, so that it is not laid out afresh for every new house.
fn roofs(standing: usize) -> usize {
    if standing <= 100 {
        return standing;
    }
    let n = if standing <= OWN_HOUSES { standing as f64 } else { OWN_HOUSES as f64 * (standing as f64 / OWN_HOUSES as f64).powf(0.6) };
    let step = (n / 40.0).floor().max(1.0);
    (((n / step).floor() * step) as usize).min(MOST_HOUSES)
}

/// What a town's waterfront has come to, by what it has built to load ships.
pub fn port(w: &World, s: usize) -> u8 {
    let speed = w.config.works.iter().zip(&w.settlements[s].works).filter(|(_, done)| **done >= 1.0).map(|(k, _)| k.handling).fold(0.0, f64::max);
    if speed >= 2.0 {
        2
    } else {
        u8::from(speed > 0.0)
    }
}

/// The town's finished works that are buildings to be seen.
fn civic(w: &World, s: usize) -> Vec<usize> {
    let town = &w.settlements[s];
    (0..w.config.works.len()).filter(|&k| w.config.works[k].drawn.is_some() && town.works[k] >= 1.0).collect()
}

pub fn key(w: &World, s: usize, site: &Site) -> Key {
    Key {
        town: s,
        seed: w.config.seed,
        water: site.water.map_or((0, 0), |d| ((d.x * 8.0).round() as i32, (d.y * 8.0).round() as i32)),
        gates: site.gates.iter().map(|g| ((g.0.x * 8.0).round() as i32, (g.0.y * 8.0).round() as i32, (g.1 * 3.0).round() as i32)).collect(),
        houses: houses(w, s, site.afield),
        buildings: buildings(w, s),
        hall: w.lords.iter().any(|l| l.seat == s),
        civic: civic(w, s),
        walled: walled(w, s, site.peak),
        port: port(w, s),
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
fn build<'a>(ground: &mut Ground<'_>, homes: &mut Vec<Plot>, fronts: &mut impl Iterator<Item = &'a (f32, Pos2, u8, Vec2)>, most: usize, round: &[Pos2], bu: f32, base: usize) {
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

/// The same way, wandering from side to side as streets and roads do: by about
/// `much` either side, leaving its two ends where they were.
fn wander(line: Vec<Pos2>, much: f32, phase: f32) -> Vec<Pos2> {
    let along: Vec<f32> = line.windows(2).scan(0.0, |d, q| {
        *d += q[0].distance(q[1]);
        Some(*d)
    })
    .collect();
    let Some(&whole) = along.last().filter(|&&l| l > 1.0) else { return line };
    let n = ((whole / much.max(1.0)).ceil() as usize).clamp(16, 160);
    let mut seg = 0;
    (0..=n).map(|i| {
        let d = whole * i as f32 / n as f32;
        while seg + 1 < along.len() && along[seg] < d {
            seg += 1;
        }
        let before = if seg == 0 { 0.0 } else { along[seg - 1] };
        let (a, b) = (line[seg], line[seg + 1]);
        let here = a.lerp(b, (d - before) / (along[seg] - before).max(0.001));
        // Bends of two or three sizes, in proportion to the width of them.
        let turn = d / (much * 9.0);
        let swing = (turn * 1.7 + phase).sin() + 0.6 * (turn * 4.1 + phase * 2.3).sin() + 0.25 * (turn * 9.7 + phase * 5.0).sin();
        let ends = (d.min(whole - d) / (much * 4.0)).min(1.0);
        here + (b - a).normalized().rot90() * swing * much * 0.62 * ends
    })
    .collect()
}

/// The stretches of a way that keep out of the water.
fn dry_runs(line: &[Pos2], wet: &dyn Fn(Pos2) -> bool) -> Vec<Vec<Pos2>> {
    let mut runs = vec![Vec::new()];
    for &p in line {
        if wet(p) {
            runs.push(Vec::new());
        } else if let Some(run) = runs.last_mut() {
            run.push(p);
        }
    }
    runs.retain(|r| r.len() > 1);
    runs
}

/// Ground taken, so that nothing is built on top of anything. What is taken is
/// kept by the square of ground it lies on, to be found quickly.
struct Ground<'a> {
    wet: &'a dyn Fn(Pos2) -> bool,
    cell: f32,
    cols: usize,
    rows: usize,
    taken: Vec<Vec<Rect>>,
    /// Points along the ways, each with the room it needs.
    lines: Vec<Vec<(Pos2, f32)>>,
    bounds: Rect,
}

impl<'a> Ground<'a> {
    fn new(bounds: Rect, wet: &'a dyn Fn(Pos2) -> bool, cell: f32) -> Ground<'a> {
        let cols = (bounds.width() / cell).ceil().max(1.0) as usize;
        let rows = (bounds.height() / cell).ceil().max(1.0) as usize;
        Ground { wet, cell, cols, rows, taken: vec![Vec::new(); cols * rows], lines: vec![Vec::new(); cols * rows], bounds }
    }

    /// The squares a rectangle lies on, those off the edge counted as the edge.
    fn squares(&self, r: Rect) -> impl Iterator<Item = usize> + use<> {
        let at = |v: f32, from: f32, n: usize| (((v - from) / self.cell).max(0.0) as usize).min(n - 1);
        let (x0, x1) = (at(r.left(), self.bounds.left(), self.cols), at(r.right(), self.bounds.left(), self.cols));
        let (y0, y1) = (at(r.top(), self.bounds.top(), self.rows), at(r.bottom(), self.bounds.top(), self.rows));
        let cols = self.cols;
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| y * cols + x))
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
            && ![r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom(), r.center()].into_iter().any(self.wet)
            && self.squares(r).all(|k| {
                !self.taken[k].iter().any(|t| t.intersects(r)) && !self.lines[k].iter().any(|&(p, half)| r.expand(half).contains(p))
            })
    }

    /// The free spot nearest to `near`, searching outward. Where the town is
    /// too full, smaller and then crowded in.
    fn place(&mut self, near: Pos2, w: f32, d: f32, seed: usize) -> Plot {
        self.place_where(near, w, d, seed, &|_| true)
    }

    /// The same, but only where `fits` allows, unless there is no such spot.
    fn place_where(&mut self, near: Pos2, w: f32, d: f32, seed: usize, fits: &dyn Fn(Pos2) -> bool) -> Plot {
        // A favoured spot that lies in the water is brought back towards the
        // town until there is ground under it.
        let near = self.ashore(near, w);
        for shrink in [1.0, 0.82, 0.66] {
            let (w, d) = (w * shrink, d * shrink);
            for i in 0..900 {
                let turn = i as f32 * 2.399 + jitter(seed, 51) * 6.3;
                let out = (i as f32).sqrt() * 9.0 * w.max(30.0) / 60.0;
                let at = near + Vec2::new(turn.cos() * out, turn.sin() * out * 0.75);
                let r = Ground::footprint(at, w, d);
                if fits(at) && self.free(r) {
                    self.take(r);
                    return Plot { at, w, d, seed, face: 3 };
                }
            }
        }
        // Nowhere that fits: crowd in wherever there is ground.
        let at = self.ashore(self.bounds.clamp(near), w);
        Plot { at, w: w * 0.66, d: d * 0.66, seed, face: 3 }
    }

    /// Dry ground for something `w` wide that would have stood at `p`: there,
    /// or as far out on another side of the town, or else nearer the middle.
    fn ashore(&self, p: Pos2, w: f32) -> Pos2 {
        let dry = |q: Pos2| [Vec2::ZERO, Vec2::new(w, 0.0), Vec2::new(-w, 0.0), Vec2::new(0.0, w), Vec2::new(0.0, -w)].iter().all(|&by| !(self.wet)(q + by));
        let middle = self.bounds.center();
        let out = p - middle;
        let round = (0..=12).flat_map(|k| [1.0, -1.0].map(|side| side * k as f32 * 0.26)).map(|turn| {
            let (sin, cos) = turn.sin_cos();
            middle + Vec2::new(out.x * cos - out.y * sin, out.x * sin + out.y * cos)
        });
        let inward = (1..=40).map(|k| p.lerp(middle, k as f32 / 40.0));
        round.filter(|&q| self.bounds.contains(q)).chain(inward).find(|&q| dry(q)).unwrap_or(middle)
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
    /// Whether a spot is down at the water.
    pub fn by_water(&self, p: Pos2) -> bool {
        self.shore.iter().any(|q| q.distance(p) < 4.0 * self.bu)
    }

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
            seaward: self.seaward,
            heart: move_to(self.heart),
            road: line(&self.road),
            lanes: self.lanes.iter().map(|l| line(l)).collect(),
            square: line(&self.square),
            piers: line(&self.piers),
            port: self.port,
            shore: line(&self.shore),
            waiting: line(&self.waiting),
            mole: line(&self.mole),
            kontors: self.kontors.iter().map(plot).collect(),
            public: self.public.as_ref().map(plot),
            shed: self.shed.as_ref().map(plot),
            inn: self.inn.as_ref().map(plot),
            rail: line(&self.rail),
            stalls: line(&self.stalls),
            net: self.net.moved(move_to),
            church: plot(&self.church),
            yard_of_graves: plot(&self.yard_of_graves),
            hall: self.hall.as_ref().map(plot),
            stores: self.stores.iter().map(plot).collect(),
            civic: self.civic.iter().map(|(k, p)| (*k, plot(p))).collect(),
            sites: self.sites.iter().map(|s| s.iter().map(plot).collect()).collect(),
            houses: self.houses.iter().map(plot).collect(),
            fields: self.fields.iter().map(|f| f.iter().map(|q| Field { left: line(&q.left), right: line(&q.right) }).collect()).collect(),
            yards: self.yards.iter().map(|&(i, c)| (i, c.map(move_to))).collect(),
            trees: self.trees.iter().map(|&(p, s, k)| (move_to(p), s * zoom, k)).collect(),
            yard: rect(self.yard),
            walls: self.walls.iter().map(|&(p, k)| (move_to(p), k)).collect(),
            towers: line(&self.towers),
        }
    }
}

/// The market square: four uneven sides, widened out of the main street.
fn square_of_town(heart: Pos2, rx: f32, ry: f32, luck: &dyn Fn(usize, u32) -> f32) -> Vec<Pos2> {
    [(-1.0, -1.0), (1.0, -0.88), (0.92, 1.0), (-0.96, 0.9)]
        .into_iter()
        .enumerate()
        .map(|(i, (x, y))| heart + Vec2::new(x * rx, y * ry) * (0.92 + 0.16 * luck(i, 7)))
        .collect()
}

/// Where the fountain stands, in a corner of the square.
pub fn fountain_at(square: &[Pos2], bu: f32) -> Pos2 {
    let r = Rect::from_points(square);
    Pos2::new(r.left() + 0.9 * bu, r.max.y - 0.45 * bu)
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

/// Lays a town out about the point (0, 0), in points of its own, `MODEL` of
/// them to a unit of the models. One with many houses takes more ground.
pub fn lay_out(w: &World, s: usize, site: &Site) -> Plan {
    let n = houses(w, s, site.afield) as f32;
    // As before up to a couple of hundred houses, then wider for the suburbs.
    let grown = (n / 70.0).sqrt().min(1.7).max((n / 190.0).sqrt()).clamp(1.0, 6.0);
    // Room beyond the houses, so that a town is not cut square by the edge of
    // its own ground.
    let size = Vec2::new(900.0, 620.0) * grown * if n > 250.0 { 1.3 } else { 1.0 };
    lay(w, s, Rect::from_center_size(Pos2::ZERO, size), 1.0, site)
}

fn lay(w: &World, s: usize, area: Rect, unit: f32, site: &Site) -> Plan {
    let fields_of = fields(w, s);
    let town = &w.settlements[s];
    let bu = MODEL * unit;
    let base = (w.config.seed as usize).wrapping_mul(131).wrapping_add(town.tile * 7);
    let luck = |k: usize, salt: u32| jitter(base.wrapping_add(k), salt);
    let at = |x: f32, y: f32| area.min + Vec2::new(x * area.width(), y * area.height());
    let harbour = site.water.is_some();
    let seaward = site.water.unwrap_or(Vec2::new(1.0, 0.0));
    let wet = |p: Pos2| (site.wet)(p.to_vec2());
    let wanted = houses(w, s, site.afield);
    let mut ground = Ground::new(Rect::from_min_max(at(0.005, 0.02), at(0.995, 0.98)), &wet, 1.5 * bu);
    // The middle of a great town is no larger than that of a lesser one.
    let core = (1.7 * (900.0 * unit) / area.width()).min(1.0);
    // The middle of the town.
    let heart = area.center();
    // How far it is to the water, going a given way.
    let shore_at = |from: Pos2, way: Vec2| (1..200).map(|k| from + way * (k as f32 * 0.25 * bu)).find(|&p| wet(p));

    // No town grows evenly: each reaches further some ways than others.
    let shape = move |a: f32| {
        let lobes = [(1.0, 0.24, 61), (2.0, 0.22, 62), (3.0, 0.17, 63), (5.0, 0.11, 64)];
        let lumpy: f32 = lobes.iter().map(|&(k, size, salt)| size * (a * k + luck(0, salt) * 6.3).sin()).sum();
        (1.0 + lumpy).clamp(0.45, 1.65)
    };
    // How far out a spot counts as being, which settles when it is built on. A
    // port clings to its waterfront, and creeps inland.
    let far_out = |p: Pos2| {
        let by = Vec2::new(p.x - heart.x, (p.y - heart.y) * 1.5);
        // A busy road draws the town out after it.
        let way = by / by.length().max(0.001);
        let drawn = site.gates.iter().map(|&(g, busy)| busy.clamp(0.0, 1.0) * way.dot(g.normalized()).max(0.0).powi(4)).fold(0.0, f32::max);
        let far = by.length() / (shape(by.y.atan2(by.x)) * (1.0 + 0.9 * drawn));
        if !harbour {
            return far;
        }
        let along = by.dot(seaward.rot90()) / by.length().max(0.001);
        far * (1.2 - 0.55 * along * along)
    };

    // The square is a market's size, however far the suburbs run: some 85 m
    // across in a town, 55 m in a village.
    let (rx, ry) = if wanted < 60 { (1.8 * bu, 1.1 * bu) } else { (2.8 * bu, 1.65 * bu) };

    // The main street winds across, through the square.
    let (phase, other) = (luck(1, 3) * 6.3, luck(2, 3) * 6.3);
    let bent = move |x: f32| (x * 4.6 + phase).sin() * 0.055 + (x * 11.0 + other).sin() * 0.016;
    let low = 0.4 * ry / area.height();
    let road_y = move |x: f32| 0.5 + low + bent(x) - bent(0.5);
    let across: Vec<Pos2> = (0..=48)
        .map(|i| {
            let x = -0.03 + 1.06 * i as f32 / 48.0;
            at(x, road_y(x))
        })
        .collect();
    // It ends where it meets the water.
    let road = dry_runs(&across, &wet).into_iter().max_by_key(Vec::len).unwrap_or_else(|| vec![heart, heart + Vec2::new(bu, 0.0)]);

    // An irregular square below the road, a ring street about the middle and
    // lanes running out from the square.
    let square = square_of_town(heart, rx, ry, &luck);
    let middle = heart + Vec2::new(0.01 * area.width(), -0.01 * area.height());
    let ring = |big: f32, from: f32, to: f32| -> Vec<Pos2> {
        (0..=56)
            .map(|i| {
                let a = from + (to - from) * i as f32 / 56.0;
                let rough = shape(a) + 0.05 * (a * 9.0 + phase).sin();
                middle + Vec2::new(a.cos() * 0.24 * area.width(), a.sin() * 0.26 * area.height()) * rough * big * core
            })
            .collect()
    };
    let mut lanes = vec![ring(1.0, 0.0, std::f32::consts::TAU)];
    if wanted > 110 {
        lanes.push(ring(1.45, 0.6, 2.6));
        lanes.push(ring(1.45, 3.4, 5.9));
    }
    for (k, &from) in square.iter().enumerate() {
        let by = from - heart;
        let a = (by.y / ry).atan2(by.x / rx) + (luck(k, 4) - 0.5) * 0.35;
        let dir = Vec2::new(a.cos() * area.width(), a.sin() * area.height());
        let to = from + dir * (0.27 + 0.14 * luck(k, 5));
        let bend = from.lerp(to, 0.5) + (to - from).rot90() * (luck(k, 6) - 0.5) * 0.45;
        lanes.push(wander(curve(from, bend, to), 0.5 * bu, luck(k, 8) * 6.3));
    }
    // Suburbs: rings further and further out, as many as the houses need, cut
    // off where they meet the water or the edge of the ground.
    let suburbs = lanes.len();
    if wanted > 250 {
        let inside = Rect::from_min_max(at(0.02, 0.04), at(0.98, 0.96));
        let mut room = 0.0;
        for k in 0..40 {
            // Each ring stands a few houses' depth outside the last.
            let big = 1.45 + (k as f32 + 1.0) * 3.4 * bu / (0.25 * area.height() * core);
            let line = ring(big, 0.0, std::f32::consts::TAU * 1.0);
            let mut run: Vec<Pos2> = Vec::new();
            for (i, &p) in line.iter().enumerate() {
                let dry = inside.contains(p) && !wet(p);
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
            let dir = Vec2::new(a.cos() * area.width(), a.sin() * area.height());
            let from = heart + Vec2::new(a.cos() * rx, a.sin() * ry) * 2.5;
            let to = inside.clamp(from + dir * 0.5);
            let way = curve(from, from.lerp(to, 0.5) + (to - from).rot90() * (luck(k, 42) - 0.5) * 0.3, to);
            lanes.push(wander(way, 1.3 * bu, luck(k, 44) * 6.3));
        }
    }
    // Streets out to the neighbouring places. The busier the way, the further
    // houses string out along it.
    let mut lanes: Vec<(Vec<Pos2>, f32)> = lanes.into_iter().map(|l| (l, 1.0)).collect();
    let ordinary = lanes.len();
    let reach = 0.5 * area.width().hypot(area.height());
    for (k, &(way, busy)) in site.gates.iter().enumerate() {
        let by = |p: &Pos2| (*p - heart).normalized().dot(way);
        let from = square.iter().copied().max_by(|a, b| by(a).total_cmp(&by(b))).unwrap_or(heart);
        let to = area.shrink(2.0 * unit).clamp(heart + way * reach);
        let bend = from.lerp(to, 0.5) + (to - from).rot90() * (luck(k, 43) - 0.5) * 0.18;
        let way = wander(curve(from, bend, to), 1.6 * bu, luck(k, 45) * 6.3);
        lanes.push((way, 1.0 + 2.5 * busy.clamp(0.0, 1.0)));
    }
    let weights: Vec<(Vec<Pos2>, f32)> = lanes.iter().flat_map(|(l, w)| dry_runs(l, &wet).into_iter().map(|r| (r, *w))).collect();
    // How many of them are the old ways and suburbs, before those out.
    let suburbs = lanes[..suburbs.min(ordinary)].iter().map(|(l, _)| dry_runs(l, &wet).len()).sum::<usize>();
    let weight: Vec<f32> = weights.iter().map(|w| w.1).collect();
    let mut lanes: Vec<Vec<Pos2>> = weights.into_iter().map(|w| w.0).collect();
    ground.keep_clear(&road, 9.0 * unit);
    for lane in &lanes {
        ground.keep_clear(lane, 5.5 * unit);
    }
    ground.take(Rect::from_points(&square).shrink(6.0 * unit));
    let yard_plot = ground.place(heart + Vec2::new(rx + 3.5 * bu, 2.0 * bu), 4.8 * bu, 2.2 * bu, base + 6);
    let yard = Rect::from_center_size(yard_plot.at - Vec2::new(0.0, 0.25 * bu), Vec2::new(4.5, 1.7) * bu);
    // Room for the heaps at its head and the station and platform at its foot.
    ground.take(Rect::from_min_max(yard.min - Vec2::new(0.35, 0.45) * bu, yard.max + Vec2::new(0.35, 0.85) * bu));
    // The line is kept clear of building, out past the yard and away from
    // the water.
    let rail: Vec<Pos2> = if w.config.transports.iter().any(|t| t.needs.is_some()) {
        let (from, to) = if seaward.x > 0.4 && harbour { (yard.right(), area.left()) } else { (yard.left(), area.right()) };
        let y = yard.bottom() + 0.55 * bu;
        let line: Vec<Pos2> = (0..=60).map(|i| Pos2::new(from + (to - from) * i as f32 / 60.0, y)).take_while(|&p| !wet(p)).collect();
        ground.keep_clear(&line, 0.45 * bu);
        // Roofs to the south of the line reach up over it: keep them back.
        let guard: Vec<Pos2> = line.iter().map(|&p| p + Vec2::new(0.0, 0.7 * bu)).collect();
        ground.keep_clear(&guard, 0.55 * bu);
        line
    } else {
        Vec::new()
    };

    // The waterfront where the shore lies nearest: piers a way apart along it,
    // more and longer as the town builds its port.
    let along_shore = seaward.rot90();
    let port = if harbour { port(w, s) } else { 0 };
    let many = if port == 0 { 1 } else { (town.berths / 6).clamp(2, 6) as usize };
    let piers: Vec<Pos2> = if harbour {
        (0..many)
            .filter_map(|k| {
                let off = (k as f32 - (many as f32 - 1.0) / 2.0) * 2.4;
                shore_at(heart + along_shore * off * bu, seaward).map(|p| p - seaward * 0.25 * bu)
            })
            .collect()
    } else {
        Vec::new()
    };
    let harbour = !piers.is_empty();
    let half = many as f32 * 1.2 + 2.0;
    let shore: Vec<Pos2> = if harbour {
        (0..=((half * 2.0 / 0.6) as usize))
            .filter_map(|k| shore_at(heart + along_shore * (k as f32 * 0.6 - half) * bu, seaward))
            .map(|p| p - seaward * 0.35 * bu)
            .collect()
    } else {
        Vec::new()
    };
    let waiting: Vec<Pos2> = if harbour {
        let side = along_shore;
        let front = shore.iter().chain(&piers).map(|p| p.to_vec2().dot(seaward)).fold(f32::MIN, f32::max);
        let (first, last) = (piers[0], piers[piers.len() - 1]);
        // Pushed out until there is water under all of the hull.
        let afloat = |p: Pos2, out: f32| {
            let mut at = p + seaward * (front + out * bu - p.to_vec2().dot(seaward));
            for _ in 0..80 {
                if [Vec2::ZERO, side * 1.3, -side * 1.3, -seaward * 1.3].iter().all(|&d| wet(at + d * bu)) {
                    break;
                }
                at += seaward * 0.5 * bu;
            }
            at
        };
        (0..crate::dock::MOORED)
            .map(|n| {
                // Off to the side; on a breakwater's closed side, out beyond it.
                let far = (5.0 + 1.5 * (n / 2) as f32) * bu;
                if port == 2 {
                    afloat(first - side * far, 11.0 + 2.0 * (n % 2) as f32)
                } else if n % 2 == 0 {
                    afloat(first - side * far, 3.6)
                } else {
                    afloat(last + side * far, 3.6)
                }
            })
            .chain((0..8).map(|n| afloat(piers[piers.len() / 2] + side * (n as f32 - 3.5) * 2.4 * bu, 21.0 + 2.0 * (n % 2) as f32)))
            .collect()
    } else {
        Vec::new()
    };
    // Out from one end of the quay, then across the front of the basin.
    let mole: Vec<Pos2> = match (port, shore.first()) {
        (2, Some(&root)) => {
            // Outside all the basin, however the coast bends.
            let front = shore.iter().map(|p| p.to_vec2().dot(seaward)).fold(f32::MIN, f32::max);
            let turn = root + seaward * (front - root.to_vec2().dot(seaward) + 7.0 * bu);
            // Straight out, round a corner, and straight across.
            let (back, on) = (turn - seaward * 2.0 * bu, turn + along_shore * 2.0 * bu);
            let mut bends = vec![root];
            bends.extend(curve(back, turn, on));
            bends.push(turn + along_shore * half * 1.3 * bu);
            let line = bends.windows(2).flat_map(|q| {
                let n = (q[0].distance(q[1]) / (0.7 * bu)).ceil().max(1.0) as usize;
                (0..n).map(move |i| q[0].lerp(q[1], i as f32 / n as f32))
            });
            line.chain(bends.last().copied()).take_while(|&p| p.distance(root) < bu || wet(p)).collect()
        }
        _ => Vec::new(),
    };
    for p in &shore {
        ground.take(Rect::from_center_size(*p - seaward * 0.9 * bu, Vec2::splat(1.4 * bu)));
    }
    // Where things that want the water are put: a little inland of the shore.
    let quay = |off: f32, back: f32| shore_at(heart + along_shore * off * bu, seaward).map(|p| p - seaward * back * bu);
    // Counting houses stand shoulder to shoulder just behind the quay.
    let kontors: Vec<Plot> = if harbour && port == 2 {
        (0..5)
            .filter_map(|k| quay((k as f32 - 2.0) * 1.15, 2.1).filter(|&p| !wet(p)).map(|p| (k, p)))
            .map(|(k, at)| {
                ground.take(Rect::from_center_size(at - Vec2::new(0.0, 0.1 * bu), Vec2::new(1.1, 0.8) * bu));
                Plot { at, w: 1.1 * bu, d: 0.8 * bu, seed: base + 60 + k, face: 3 }
            })
            .collect()
    } else {
        Vec::new()
    };

    let shed = piers.get(piers.len() / 2).map(|&p| ground.place(p - seaward * 2.6 * bu, 1.5 * bu, 1.0 * bu, base + 72));

    // From the Renaissance a town of any size has its public scales at the
    // head of the square, and later a corn exchange.
    let public = (assets::year(w) >= 1550 && wanted >= 150).then(|| {
        let top = square[0].lerp(square[1], 0.66);
        let at = top - Vec2::new(0.0, 0.1 * bu);
        ground.take(Rect::from_center_size(at - Vec2::new(0.0, 0.5 * bu), Vec2::new(1.7, 1.0) * bu));
        Plot { at, w: 1.6 * bu, d: 0.95 * bu, seed: base + 70, face: 3 }
    });
    let own = public.map(|p| Rect::from_center_size(p.at - Vec2::new(0.0, 0.45 * bu), Vec2::new(1.6, 0.9) * bu));
    // The lord's hall stands at the head of the square and faces the market,
    // with nothing built before it.
    let lord_at = w.lords.iter().any(|l| l.seat == s).then(|| square[0].lerp(square[1], if public.is_some() { 0.18 } else { 0.7 }) - Vec2::new(0.0, 0.1 * bu)).filter(|&p| !wet(p));
    let lord = lord_at.map(|at| {
        ground.take(Rect::from_min_max(at - Vec2::new(1.3, 1.1) * bu, at + Vec2::new(1.3, 0.1) * bu));
        Plot { at, w: 2.1 * bu, d: 0.9 * bu, seed: base + 2, face: 3 }
    });
    // No house may stand so that its roof comes before the hall.
    let before_hall = lord_at.map(|at| Rect::from_min_max(at - Vec2::new(1.6, 1.3) * bu, at + Vec2::new(1.6, 1.8) * bu));
    // Burghers' houses close the square wall to wall, facing in, broken only
    // where a street comes in. They share their side walls, so only the
    // streets and the water stop them.
    let mut frontage: Vec<Plot> = Vec::new();
    for k in 0..square.len() {
        let (a, b) = (square[k], square[(k + 1) % square.len()]);
        let along = (b - a).normalized();
        let out = -along.rot90();
        let out = if out.dot(a.lerp(b, 0.5) - heart) < 0.0 { -out } else { out };
        let (face, size) = facing(-out);
        let size = size * bu;
        let step = (size.x * along.x.abs() + size.y * along.y.abs()).max(0.4 * bu) * 0.82;
        let n = (a.distance(b) / step).round().max(1.0) as usize;
        for i in 0..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            let spot = p + out * (size.x * 0.5 * out.x.abs() + size.y * 0.5 * out.y.abs());
            let crowded = frontage.iter().any(|h| h.at.distance(spot) < 0.55 * bu);
            let public = own.is_some_and(|r| r.contains(spot)) || before_hall.is_some_and(|r| r.contains(spot));
            let railway = !rail.is_empty() && yard.expand2(Vec2::new(0.3, 0.4) * bu).contains(spot) || rail.iter().any(|r| (r.x - spot.x).abs() < 0.6 * bu && (r.y - 0.4 * bu..r.y + 1.15 * bu).contains(&spot.y));
            if frontage.len() < wanted && !crowded && !public && !railway && !wet(spot) && !ground.way_near(spot, 0.42 * bu) {
                ground.take(Rect::from_center_size(spot - Vec2::new(0.0, size.y * 0.1), size * 0.7));
                frontage.push(Plot { at: spot, w: bu, d: 0.72 * bu, seed: base + 1000 + frontage.len(), face });
            }
        }
    }
    // The inn, with its yard, by the corner the busiest road comes in at.
    let inn = site.gates.iter().max_by(|a, b| a.1.total_cmp(&b.1)).filter(|_| wanted >= 60).map(|&(way, _)| {
        let by = |p: &Pos2| (*p - heart).normalized().dot(way);
        let corner = square.iter().copied().max_by(|a, b| by(a).total_cmp(&by(b))).unwrap_or(heart);
        ground.place(corner + way * 1.6 * bu, 1.8 * bu, 1.2 * bu, base + 71)
    });
    let church = ground.place(Pos2::new(heart.x - 1.2 * bu, heart.y - ry - 1.6 * bu), 2.0 * bu, 0.95 * bu, base + 1);
    let graves = ground.place(church.at + Vec2::new(-2.2 * bu, 0.2 * bu), 2.2 * bu, 1.3 * bu, base + 2);
    let hall = lord.or_else(|| w.lords.iter().any(|l| l.seat == s).then(|| ground.place(Pos2::new(heart.x + 2.2 * bu, heart.y - ry - 1.8 * bu), 2.1 * bu, 0.9 * bu, base + 2)));
    // Stores by the water, or by the square where there is none.
    let stores: Vec<Plot> = (0..w.config.stores.len())
        .map(|k| {
            let inland = heart + Vec2::new((3.0 + 2.2 * k as f32) * bu, -1.8 * bu);
            let near = if harbour { quay(-2.0 + 3.5 * k as f32, 1.6).unwrap_or(inland) } else { inland };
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
            // A market hall stands in the square itself, at its head.
            if work.drawn.as_deref() == Some("hall") {
                let at = heart + Vec2::new(0.0, -0.3 * ry);
                return (k, Plot { at, w: 1.6 * big * bu, d: 0.95 * big * bu, seed: base + 40 + k, face: 3 });
            }
            let near = match work.drawn.as_deref() {
                Some("warehouse") if harbour => quay(3.0 - 2.0 * step, 1.8).unwrap_or(heart),
                Some("warehouse") => heart + Vec2::new((2.0 + step) * bu, 2.2 * bu),
                Some("townhouse") => Pos2::new(heart.x + rx + bu, heart.y - 0.5 * bu),
                _ => heart + Vec2::new(-rx - (1.0 + step * 0.7) * bu, ry + step * 0.4 * bu),
            };
            (k, ground.place(near, 1.6 * big * bu, 0.95 * big * bu, base + 40 + k))
        })
        .collect();

    // Stalls stand shoulder to shoulder in rows that bow round the square,
    // clear of the hall, the fountain and the cart way through.
    let mut stalls: Vec<Pos2> = Vec::new();
    for row in -4..=4 {
        for col in -7..=7 {
            // Not ruled: each is set down a little off its mark.
            let n = ((row + 6) * 31 + col + 9) as usize;
            let x = col as f32 * 0.68 + if row % 2 == 0 { 0.0 } else { 0.3 };
            let y = row as f32 * 0.6 + 0.02 * x * x * if row < 0 { -1.0 } else { 1.0 };
            let p = heart + Vec2::new(x + (luck(n, 51) - 0.5) * 0.18, y + (luck(n, 52) - 0.5) * 0.12) * bu;
            let inside = inside_hull(&hull(square.clone()), heart + (p - heart) * 1.12);
            let hall = civic.iter().any(|(k, plot)| w.config.works[*k].drawn.as_deref() == Some("hall") && Rect::from_center_size(plot.at - Vec2::new(0.0, plot.d * 0.4), Vec2::new(plot.w, plot.d * 1.8)).contains(p));
            let fountain = p.distance(fountain_at(&square, bu)) < 0.6 * bu;
            let street = road.iter().any(|q| (q.y - p.y).abs() < 0.28 * bu && (q.x - p.x).abs() < 0.8 * bu);
            let lords = before_hall.is_some_and(|r| r.contains(p));
            if inside && !hall && !fountain && !street && !lords {
                stalls.push(p);
            }
        }
    }
    let rank = |p: &Pos2| Vec2::new(p.x - heart.x, (p.y - heart.y) * 1.3).length();
    stalls.sort_by(|a, b| rank(a).total_cmp(&rank(b)));
    stalls.truncate(64);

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
                    let waterside = matches!(look, Look::Fishery | Look::Saltpan);
                    let shore = if waterside && harbour { quay(if pick % 2 == 0 { 1.0 } else { -1.0 } * (4.0 + pick as f32), 1.0) } else { None };
                    let near = shore.unwrap_or_else(|| at(x, y));
                    // Brine pans and fishers stay on the foreshore, and smoke,
                    // pits and beasts stay out of the middle of the town.
                    let shore_only = waterside && harbour;
                    let outside = matches!(look, Look::Mine | Look::Furnace | Look::Woodcutter | Look::Pasture | Look::Saltpan);
                    let fits = |p: Pos2| {
                        let by_water = (1..=5).any(|k| wet(p + seaward * (k as f32 * 0.5 * bu)));
                        (!shore_only || by_water) && (!outside || p.distance(heart) > rx + 3.5 * bu)
                    };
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
                    ground.place_where(near, bw * big * bu, bd * big * bu, base + 100 + site.recipe * 10 + nth * 3 + i, &fits)
                })
                .collect()
        })
        .collect();

    // Houses line the ways, turned to face them, filling out from the square.
    let mut fronts: Vec<(f32, Pos2, u8, Vec2)> = Vec::new();
    for (l, line) in std::iter::once(&road).chain(&lanes).enumerate() {
        let busy = if l == 0 { 1.0 } else { weight[l - 1] };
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
                    let spot = p - to * (clear + back * (size.y + 0.65 * bu));
                    let far = far_out(spot);
                    fronts.push(((far + back * 2.0 * bu) / busy, spot, face, size));
                }
            }
        }
    }
    fronts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut homes: Vec<Plot> = frontage;
    let mut next = fronts.iter();
    // The old town first, the wall round it, and the rest outside.
    let old = if walled(w, s, site.peak) { wanted.min(WITHIN_WALLS) } else { wanted };
    build(&mut ground, &mut homes, &mut next, old, &[], bu, base);
    while homes.len() < old {
        let n = homes.len();
        let near = at(0.15 + 0.7 * luck(n, 13), 0.15 + 0.7 * luck(n, 14));
        homes.push(ground.place(near, bu, 0.6 * bu, base + 3000 + n));
    }

    // A wall about a seat or a great town, open wherever a way runs through it.
    let mut walls = Vec::new();
    let mut towers: Vec<Pos2> = Vec::new();
    let mut round = Vec::new();
    if walled(w, s, site.peak) {
        let mut corners = Vec::new();
        for plot in homes.iter().chain([&church, &graves]) {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                corners.push(plot.at + Vec2::new(a.cos() * 1.15, a.sin() * 0.85) * bu);
            }
        }
        let inside = Rect::from_min_max(at(0.02, 0.04), at(0.98, 0.96));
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
                // The waterfront is left open to the ships.
                let front = |p: Pos2| harbour && wet(p + seaward * 1.8 * bu);
                let open = gate(mid, &ground) || ground.built_on(mid) || wet(mid) || front(mid);
                if !open {
                    walls.push((mid, heading));
                }
                // Towers at the corners and either side of a gate.
                let here = a.lerp(b, i as f32 / n as f32);
                let wanted = i == 0 || open != was_open || i % 7 == 0;
                if wanted && !gate(here, &ground) && !wet(here) && !front(here) && towers.iter().all(|t| t.distance(here) > 1.4 * bu) {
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
        let near = at(0.05 + 0.9 * luck(n, 13), 0.05 + 0.9 * luck(n, 14));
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

    // Back yards, for houses off the square with room behind them.
    let shut = Rect::from_points(&square).expand(1.1 * bu);
    let mut yards = Vec::new();
    for (i, house) in homes.iter().enumerate() {
        if shut.contains(house.at) {
            continue;
        }
        let a = (f32::from(house.face) - 3.0) * 22.5_f32.to_radians();
        let along = Vec2::new(a.cos(), a.sin() * SQUASH);
        let back = Vec2::new(-a.sin(), -a.cos() * SQUASH);
        // Which way, how far off the yard starts and ends, and half its width.
        let behind = (back, 0.28, 0.9, along * 0.43);
        let right = (along, 0.55, 1.15, back * 0.36);
        let left = (-along, 0.55, 1.15, back * 0.36);
        // What lies behind a house facing us is hidden by its own roof: there
        // the yard goes beside it, if there is room.
        let tries = if back.y < -0.2 { [right, left, behind] } else { [behind, right, left] };
        for (way, from, to, half) in tries {
            let (near, far, half) = (house.at + way * from * bu, house.at + way * to * bu, half * bu);
            let start = near.lerp(far, 0.2);
            let clear = Rect::from_points(&[start - half, start + half, far - half, far + half]).shrink(0.04 * bu);
            if ground.free(clear) {
                ground.take(clear);
                yards.push((i, [near - half, near + half, far + half, far - half]));
                break;
            }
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
        // Trees of its own only close about the town; beyond, the map's woods.
        if out > 0.48 {
            continue;
        }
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

    let inn = inn.filter(|_| !civic.iter().any(|(k, _)| w.config.works[*k].drawn.as_deref() == Some("townhouse")));

    // The ways as one network, with a door to it from all that send or take
    // goods. Journeys run from each store, and from the square.
    let mut ring = square.clone();
    ring.push(square[0]);
    let apron: Vec<Pos2> = shore.iter().map(|&p| p - seaward * 0.7 * bu).collect();
    let ways: Vec<&[Pos2]> = std::iter::once(&road[..]).chain(lanes.iter().map(Vec::as_slice)).chain([&ring[..]]).chain((port > 0).then_some(&apron[..])).collect();
    let doors: Vec<Pos2> = piers.iter().copied().chain(shed.iter().map(|p| p.at)).chain(sites.iter().flatten().map(|p| p.at)).collect();
    let hubs: Vec<Pos2> = stores.iter().map(|p| p.at).chain([heart]).collect();
    let net = Net::new(&ways, &doors, &hubs, &wet, bu);

    Plan { area, unit, bu, harbour, seaward, heart, road, lanes, square, piers, port, shore, waiting, mole, kontors, public, shed, inn, rail, stalls, net, church, yard_of_graves: graves, hall, stores, civic, sites, fields, houses: homes, yards, trees, yard, walls, towers }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::config::Config;

    /// A world's first day, without rehearsing: all that a layout reads.
    fn unrehearsed(pack: &str) -> World {
        let mut c = Config::parse(pack).unwrap();
        c.labour.settle_days = 0;
        World::new(c)
    }

    fn world() -> World {
        unrehearsed(include_str!("../../../packs/northern_1400.toml"))
    }

    fn peopled(w: &mut World, t: usize, people: u32) {
        w.settlements[t].population = people;
        w.settlements[t].houses = f64::from(people) / w.config.people.house_size;
    }

    fn dry(_: Vec2) -> bool {
        false
    }

    fn inland<'a>(wet: &'a dyn Fn(Vec2) -> bool) -> Site<'a> {
        Site { water: None, wet, gates: Vec::new(), peak: 0, afield: 0.0 }
    }

    #[test]
    fn no_house_stands_in_the_goods_yard_or_roofs_the_railway() {
        let mut w = unrehearsed(include_str!("../../../packs/steam_1850.toml"));
        for t in 0..w.settlements.len() {
            peopled(&mut w, t, 900);
            let plan = lay_out(&w, t, &inland(&dry));
            let bu = plan.bu;
            let station = Rect::from_center_size(Pos2::new(plan.yard.center().x, plan.yard.bottom() + 0.35 * bu), Vec2::new(2.3, 0.85) * bu);
            for h in &plan.houses {
                assert!(!plan.yard.expand2(Vec2::new(0.3, 0.4) * bu).contains(h.at) && !station.contains(h.at), "town {t}: a house in the yard at {:?}", h.at);
                let roofs = plan.rail.iter().any(|r| (h.at.x - r.x).abs() < 0.6 * bu && (r.y - 0.4 * bu..r.y + 1.15 * bu).contains(&h.at.y));
                assert!(!roofs, "town {t}: a roof over the line at {:?}", h.at);
            }
        }
    }

    #[test]
    fn a_great_town_has_room_for_its_houses_and_its_old_wall() {
        let mut w = world();
        for people in [600, 3_500, 20_000, 200_000] {
            for t in 0..w.settlements.len() {
                peopled(&mut w, t, people);
                let plan = lay_out(&w, t, &inland(&dry));
                assert_eq!(plan.houses.len(), houses(&w, t, 0.0));
                // Few are crowded on top of one another for want of room.
                let mut spots: Vec<(i32, i32)> = plan.houses.iter().map(|h| ((h.at.x * 4.0) as i32, (h.at.y * 4.0) as i32)).collect();
                spots.sort_unstable();
                spots.dedup();
                assert!(spots.len() * 100 >= plan.houses.len() * 98, "{people} in town {t}: {} spots for {}", spots.len(), plan.houses.len());
            }
        }
    }

    #[test]
    fn boats_keep_to_the_water_and_clear_of_the_breakwater_and_each_other() {
        // Whether two stretches cross.
        let cross = |a: Pos2, b: Pos2, c: Pos2, d: Pos2| {
            let turn = |p: Pos2, q: Pos2, r: Pos2| (q - p).x * (r - p).y - (q - p).y * (r - p).x;
            turn(a, b, c) * turn(a, b, d) < 0.0 && turn(c, d, a) * turn(c, d, b) < 0.0
        };
        for built in [0.0, 1.0] {
            let mut w = world();
            for s in &mut w.settlements {
                s.works.iter_mut().for_each(|x| *x = built);
            }
            // A straight coast and coasts that slant either way.
            for slant in [0.0, 0.3, -0.3, 0.6, -0.6] {
                for berths in [6, 24, 48] {
                    w.settlements[0].berths = berths;
                    let coast = move |p: Vec2| p.x < -250.0 + slant * p.y;
                    let plan = lay_out(&w, 0, &Site { water: Some(Vec2::new(-1.0, 0.0)), wet: &coast, gates: Vec::new(), peak: 0, afield: 0.0 });
                    if !plan.harbour {
                        continue;
                    }
                    assert_eq!(built > 0.0, !plan.mole.is_empty(), "a great port has a breakwater");
                    let wet = |p: Pos2| coast(p.to_vec2());
                    for &p in &plan.waiting {
                        assert!(wet(p), "slant {slant}, {berths} berths: waiting aground at {p:?}");
                    }
                    let mut along: Vec<f32> = Vec::new();
                    for bay in 0..4 {
                        // The widest hull, for which there is least room.
                        let stop = crate::dock::berth(&plan, bay, false, crate::dock::half_beam(sim_core::config::Craft::Ship));
                        along.push(stop.to_vec2().dot(plan.seaward.rot90()) / plan.bu);
                        for leg in crate::dock::way_in(&plan, stop).windows(2) {
                            for k in 0..=40 {
                                let p = leg[0].lerp(leg[1], k as f32 / 40.0);
                                assert!(wet(p), "slant {slant}, {berths} berths, bay {bay}: aground at {p:?} on {leg:?}");
                            }
                            assert!(!plan.mole.windows(2).any(|m| cross(leg[0], leg[1], m[0], m[1])), "slant {slant}, {berths} berths, bay {bay}: over the breakwater on {leg:?}");
                        }
                    }
                    along.sort_by(f32::total_cmp);
                    assert!(along.windows(2).all(|x| x[1] - x[0] > 0.75), "lanes too close: {along:?}");
                }
            }
        }
    }

    #[test]
    fn a_moored_ship_lies_clear_of_its_pier() {
        let mut w = world();
        w.settlements[0].berths = 24;
        w.settlements[0].works.iter_mut().for_each(|x| *x = 1.0);
        for (x, y) in [(-1.0, 0.0), (-0.9, -0.4), (-0.7, 0.7), (0.0, 1.0)] {
            let sea = Vec2::new(x, y).normalized();
            let coast = move |p: Vec2| p.dot(sea) > 250.0;
            let plan = lay_out(&w, 0, &Site { water: Some(sea), wet: &coast, gates: Vec::new(), peak: 0, afield: 0.0 });
            if !plan.harbour {
                continue;
            }
            let side = plan.seaward.rot90();
            for bay in 0..2 * plan.piers.len() {
                let ship = crate::dock::berth(&plan, bay, false, 0.42);
                let root = plan.piers[bay % plan.piers.len()];
                let across = (ship - root).dot(side) / plan.bu;
                // The hull as the tilted view shows it, past the deck's edge.
                let hull = 0.42 * Vec2::new(side.x, side.y * crate::sprites::SQUASH).length();
                assert!(across.abs() - hull >= crate::dock::DECK, "bay {bay}: {across}");
                // Down the screen from the pier it is drawn over it; up, under.
                let down = side.y * across.signum();
                let depth = crate::dock::drawn_at(&plan, bay, ship);
                assert!(down < 0.05 || depth > root.y, "bay {bay} is drawn under its pier");
                assert!(down > -0.05 || depth < root.y, "bay {bay} is drawn over its pier");
            }
        }
    }

    #[test]
    fn piers_face_the_water_and_inland_towns_have_none() {
        let mut w = world();
        peopled(&mut w, 0, 600);
        // Sea to the west.
        let west = |p: Vec2| p.x < -250.0;
        let plan = lay_out(&w, 0, &Site { water: Some(Vec2::new(-1.0, 0.0)), wet: &west, gates: Vec::new(), peak: 0, afield: 0.0 });
        assert!(plan.harbour && !plan.piers.is_empty());
        assert!(plan.piers.iter().all(|p| p.x < 0.0));
        assert!(plan.houses.iter().all(|h| !west(h.at.to_vec2())));
        let plan = lay_out(&w, 0, &inland(&dry));
        assert!(!plan.harbour && plan.piers.is_empty());
    }

    #[test]
    fn nothing_is_built_in_the_water() {
        let mut w = world();
        // Sea close by on the side most trades favour.
        for (way, shore) in [(Vec2::new(-1.0, 0.0), 200.0), (Vec2::new(1.0, 0.0), 200.0), (Vec2::new(0.0, -1.0), 150.0)] {
            let wet = move |p: Vec2| p.dot(way) > shore;
            for t in 0..w.settlements.len() {
                peopled(&mut w, t, 1500);
                let plan = lay_out(&w, t, &Site { water: Some(way), wet: &wet, gates: Vec::new(), peak: 0, afield: 0.0 });
                let built = plan.sites.iter().flatten().chain(&plan.stores).chain(plan.civic.iter().map(|c| &c.1)).chain(&plan.houses);
                for plot in built.chain([&plan.church, &plan.yard_of_graves]) {
                    assert!(!wet(plot.at.to_vec2()), "town {t}: {:?} in the water", plot.at);
                }
            }
        }
    }

    #[test]
    fn houses_string_out_along_the_busy_way() {
        let mut w = world();
        // About 800 households, once counted as real ones.
        peopled(&mut w, 0, 40);
        let gates = vec![(Vec2::new(0.0, -1.0), 1.0), (Vec2::new(0.0, 1.0), 0.0)];
        let plan = lay_out(&w, 0, &Site { water: None, wet: &dry, gates, peak: 0, afield: 0.0 });
        let out = |side: f32| plan.houses.iter().filter(|h| (h.at.y - plan.heart.y) * side > 200.0 && (h.at.x - plan.heart.x).abs() < 120.0).count();
        assert!(out(-1.0) > out(1.0), "north {} south {}", out(-1.0), out(1.0));
    }

    #[test]
    fn a_town_does_not_grow_as_evenly_as_a_circle() {
        let mut w = world();
        // Large enough for suburbs, on dry ground with no way out drawing it.
        peopled(&mut w, 0, 40);
        let site = Site { water: None, wet: &|_| false, gates: Vec::new(), peak: 0, afield: 0.0 };
        let plan = lay_out(&w, 0, &site);
        // The furthest house in each eighth of the compass.
        let mut reach = [0.0_f32; 8];
        for house in &plan.houses {
            let v = house.at.to_vec2();
            let way = ((v.y.atan2(v.x) / std::f32::consts::TAU * 8.0).floor() as i32).rem_euclid(8) as usize;
            reach[way] = reach[way].max(v.length());
        }
        let (least, most) = reach.iter().fold((f32::MAX, 0.0_f32), |(a, b), &r| (a.min(r), b.max(r)));
        assert!(most > 1.4 * least, "{reach:?}");
    }

    #[test]
    fn streets_reach_every_pier_and_workshop_from_every_store() {
        let mut w = world();
        let west = |p: Vec2| p.x < -420.0;
        for t in 0..w.settlements.len() {
            peopled(&mut w, t, 40);
            let plan = lay_out(&w, t, &Site { water: Some(Vec2::new(-1.0, 0.0)), wet: &west, gates: Vec::new(), peak: 0, afield: 0.0 });
            let doors = plan.piers.iter().copied().chain(plan.sites.iter().flatten().map(|p| p.at));
            for door in doors {
                for hub in 0..=plan.stores.len() {
                    let way = plan.net.path(hub, door).unwrap();
                    let end = way[way.len() - 1];
                    assert!(end.distance(door) < plan.bu, "town {t}: stops {} short of {door:?}", end.distance(door) / plan.bu);
                    assert!(way.iter().all(|p| !west(p.to_vec2())), "town {t}: through the water");
                }
            }
        }
    }

    #[test]
    fn the_square_is_a_markets_size_and_no_works_stand_on_it() {
        let mut w = world();
        let west = |p: Vec2| p.x < -420.0;
        for t in 0..w.settlements.len() {
            peopled(&mut w, t, 2000);
            let plan = lay_out(&w, t, &Site { water: Some(Vec2::new(-1.0, 0.0)), wet: &west, gates: Vec::new(), peak: 0, afield: 0.0 });
            let square = Rect::from_points(&plan.square);
            assert!(square.width() < 6.8 * plan.bu, "town {t}: {} across", square.width() / plan.bu);
            for plot in plan.sites.iter().flatten() {
                assert!(!square.contains(plot.at), "town {t}: works on the square");
            }
        }
    }

    #[test]
    fn houses_close_the_square_but_for_the_streets() {
        let mut w = world();
        let dry = |_: Vec2| false;
        for t in 0..w.settlements.len() {
            peopled(&mut w, t, 2000);
            let plan = lay_out(&w, t, &inland(&dry));
            let street = |p: Pos2| std::iter::once(&plan.road).chain(&plan.lanes).flatten().any(|q| q.distance(p) < 0.9 * plan.bu);
            let (mut open, mut all) = (0, 0);
            for k in 0..plan.square.len() {
                let (a, b) = (plan.square[k], plan.square[(k + 1) % plan.square.len()]);
                for i in 0..20 {
                    let p = a.lerp(b, i as f32 / 20.0);
                    all += 1;
                    if !street(p) && !plan.houses.iter().any(|h| h.at.distance(p) < 1.1 * plan.bu) {
                        open += 1;
                    }
                }
            }
            assert!(open * 10 < all, "town {t}: {open} of {all} of the frontage is open");
        }
    }

    #[test]
    fn walls_outlast_the_people_who_built_them() {
        let mut w = world();
        w.lords.clear();
        peopled(&mut w, 0, 40);
        assert!(lay_out(&w, 0, &inland(&dry)).walls.is_empty());
        let once = Site { water: None, wet: &dry, gates: Vec::new(), peak: 2500, afield: 0.0 };
        assert!(!lay_out(&w, 0, &once).walls.is_empty());
    }
}
