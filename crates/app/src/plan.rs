//! Where things stand in a town: winding ways, a square, a waterfront, and
//! buildings fitted around them. The same town is always laid out the same.

use crate::art::jitter;
use eframe::egui::{Pos2, Rect, Vec2};
use sim_core::World;
use sim_core::config::{Look, Style};

/// Workers one drawn building stands for.
const HANDS_A_BUILDING: f64 = 14.0;
const MOST_BUILDINGS: usize = 5;
const MOST_HOUSES: usize = 90;
/// Towns of this many people have a wall, in the days of walls.
const WALLED: u32 = 700;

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
    walled: bool,
}

/// One building or field. `at` is the middle of its front, on the ground.
pub struct Plot {
    pub at: Pos2,
    pub w: f32,
    pub d: f32,
    /// Varies the style from its neighbours.
    pub seed: usize,
}

pub struct Plan {
    pub area: Rect,
    /// Points for each unit of the drawing.
    pub unit: f32,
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
    pub hall: Option<Plot>,
    pub stores: Vec<Plot>,
    /// The buildings of each of the town's trades.
    pub sites: Vec<Vec<Plot>>,
    pub houses: Vec<Plot>,
    pub trees: Vec<(Pos2, f32)>,
    /// Where idle carts stand.
    pub yard: Rect,
    /// Lengths of town wall and the towers on it; none for a small town.
    pub walls: Vec<(Pos2, Pos2)>,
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

/// Houses drawn, and how many real ones each stands for.
pub fn houses(w: &World, s: usize) -> (usize, usize) {
    let town = &w.settlements[s];
    let lived = (f64::from(town.population) / w.config.people.house_size).ceil() as usize;
    let standing = (town.houses.ceil() as usize).max(lived);
    let per = standing.div_ceil(MOST_HOUSES).max(1);
    (standing.div_ceil(per), per)
}

pub fn key(w: &World, s: usize, area: Rect) -> Key {
    Key {
        town: s,
        seed: w.config.seed,
        size: (area.width() as i32 / 8, area.height() as i32 / 8),
        houses: houses(w, s).0,
        buildings: buildings(w, s),
        hall: w.lords.iter().any(|l| l.seat == s),
        walled: walled(w, s),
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

fn curve(a: Pos2, bend: Pos2, b: Pos2) -> Vec<Pos2> {
    (0..=14).map(|i| {
        let t = i as f32 / 14.0;
        a.lerp(bend, t).lerp(bend.lerp(b, t), t)
    })
    .collect()
}

/// Ground taken, so that nothing is built on top of anything.
struct Ground {
    taken: Vec<Rect>,
    lines: Vec<(Pos2, f32)>,
    bounds: Rect,
    shore: Vec<Pos2>,
}

impl Ground {
    fn shore_x(&self, y: f32) -> f32 {
        let k = self.shore.iter().position(|p| p.y >= y).unwrap_or(self.shore.len() - 1).max(1);
        let (a, b) = (self.shore[k - 1], self.shore[k]);
        a.x + (b.x - a.x) * ((y - a.y) / (b.y - a.y).max(1e-3)).clamp(0.0, 1.0)
    }

    /// The ground a building would take.
    fn footprint(at: Pos2, w: f32, d: f32) -> Rect {
        Rect::from_min_max(at - Vec2::new(w * 0.55, d * 0.75 + w * 0.3), at + Vec2::new(w * 0.55 + d * 0.4, 3.0))
    }

    fn free(&self, r: Rect) -> bool {
        self.bounds.contains_rect(r)
            && r.right() < self.shore_x(r.top()).min(self.shore_x(r.bottom())) - 2.0
            && !self.taken.iter().any(|t| t.intersects(r))
            && !self.lines.iter().any(|&(p, half)| r.expand(half).contains(p))
    }

    /// The free spot nearest to `near`, searching outward. Where the town is
    /// too full, smaller and then crowded in.
    fn place(&mut self, near: Pos2, w: f32, d: f32, seed: usize) -> Plot {
        for shrink in [1.0, 0.82, 0.66] {
            let (w, d) = (w * shrink, d * shrink);
            for i in 0..700 {
                let turn = i as f32 * 2.399 + jitter(seed, 51) * 6.3;
                let out = (i as f32).sqrt() * 9.0 * w.max(30.0) / 50.0;
                let at = near + Vec2::new(turn.cos() * out, turn.sin() * out * 0.75);
                let r = Ground::footprint(at, w, d);
                if self.free(r) {
                    self.taken.push(r);
                    return Plot { at, w, d, seed };
                }
            }
        }
        let at = self.bounds.clamp(near);
        Plot { at, w: w * 0.66, d: d * 0.66, seed }
    }

    fn keep_clear(&mut self, line: &[Pos2], half: f32) {
        for pair in line.windows(2) {
            let n = (pair[0].distance(pair[1]) / 6.0).ceil().max(1.0) as usize;
            self.lines.extend((0..n).map(|i| (pair[0].lerp(pair[1], i as f32 / n as f32), half)));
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
        let plot = |p: &Plot| Plot { at: move_to(p.at), w: p.w * zoom, d: p.d * zoom, seed: p.seed };
        Plan {
            area: rect(self.area),
            unit: self.unit * zoom,
            harbour: self.harbour,
            shore: line(&self.shore),
            road: line(&self.road),
            lanes: self.lanes.iter().map(|l| line(l)).collect(),
            square: line(&self.square),
            piers: line(&self.piers),
            church: plot(&self.church),
            hall: self.hall.as_ref().map(plot),
            stores: self.stores.iter().map(plot).collect(),
            sites: self.sites.iter().map(|s| s.iter().map(plot).collect()).collect(),
            houses: self.houses.iter().map(plot).collect(),
            trees: self.trees.iter().map(|&(p, s)| (move_to(p), s * zoom)).collect(),
            yard: rect(self.yard),
            walls: self.walls.iter().map(|&(a, b)| (move_to(a), move_to(b))).collect(),
            towers: line(&self.towers),
        }
    }
}

pub fn lay_out(w: &World, s: usize, area: Rect) -> Plan {
    let town = &w.settlements[s];
    let unit = (area.width() / 900.0)
        .min(area.height() / 620.0)
        .max((area.width() * area.height() / (900.0 * 620.0)).sqrt() * 0.85);
    let base = (w.config.seed as usize).wrapping_mul(131).wrapping_add(town.tile * 7);
    let luck = |k: usize, salt: u32| jitter(base.wrapping_add(k), salt);
    let at = |x: f32, y: f32| area.min + Vec2::new(x * area.width(), y * area.height());
    let harbour = town.harbour;

    // The water's edge wanders; inland it is far off to the right.
    let edge = if harbour { 0.82 } else { 1.2 };
    let shore: Vec<Pos2> = (0..=12)
        .map(|i| {
            let y = 0.08 + 0.92 * i as f32 / 12.0;
            let sway = (i as f32 * 0.7 + luck(0, 1) * 6.0).sin() * 0.022 + (luck(i, 2) - 0.5) * 0.02;
            at(edge + sway, y)
        })
        .collect();
    let mut ground = Ground {
        taken: Vec::new(),
        lines: Vec::new(),
        bounds: Rect::from_min_max(at(0.005, 0.11), at(0.995, 0.975)),
        shore: shore.clone(),
    };
    let right = if harbour { edge - 0.015 } else { 1.0 };

    // The main road runs across, with straight streets off and beside it.
    let phase = luck(1, 3) * 6.3;
    let road_y = |x: f32| 0.6 + (x * 4.0 + phase).sin() * 0.012;
    let road: Vec<Pos2> = (0..=40).map(|i| {
        let end = ground.shore_x(at(0.0, road_y(right)).y) - 16.0 * unit;
        let x = -0.02 + ((end - area.left()) / area.width() + 0.02) * i as f32 / 40.0;
        at(x, road_y(x))
    })
    .collect();
    let straight = |a: Pos2, b: Pos2| curve(a, a.lerp(b, 0.5), b);
    // Three along and three down; where they end differs from town to town.
    let mut lanes = Vec::new();
    for (k, &(y, from, to)) in [(0.40, 0.17, 0.72), (0.80, 0.12, 0.76)].iter().enumerate() {
        let shift = (luck(k, 4) - 0.5) * 0.05;
        lanes.push(straight(at((from + shift) * right, y), at((to + shift) * right, y)));
    }
    for (k, &(x, from, to)) in [(0.215, 0.27, 0.90), (0.505, 0.22, 0.93), (0.68, 0.33, 0.86)].iter().enumerate() {
        let x = (x + (luck(k, 5) - 0.5) * 0.015) * right;
        lanes.push(straight(at(x, from + (luck(k, 6) - 0.5) * 0.06), at(x, to)));
    }
    ground.keep_clear(&road, 11.0 * unit);
    for lane in &lanes {
        ground.keep_clear(lane, 7.0 * unit);
    }

    // The square, below the road, and ground for idle carts.
    let paved = Rect::from_min_max(at(0.245 * right, 0.635), at(0.48 * right, 0.775));
    let square: Vec<Pos2> = vec![paved.left_top(), paved.right_top(), paved.right_bottom(), paved.left_bottom()];
    ground.taken.push(paved);
    let yard = Rect::from_min_max(at(0.74 * right, road_y(0.8 * right) + 0.05), at(0.95 * right, road_y(0.8 * right) + 0.16));
    ground.taken.push(yard);

    let piers: Vec<Pos2> = if harbour {
        [0.42, 0.60, 0.78].iter().map(|&y| {
            let y = at(0.0, y).y;
            Pos2::new(ground.shore_x(y), y)
        })
        .collect()
    } else {
        Vec::new()
    };

    let church = ground.place(at(0.36 * right, road_y(0.36 * right) - 0.06), 46.0 * unit, 40.0 * unit, base + 1);
    let hall = w.lords.iter().any(|l| l.seat == s).then(|| ground.place(at(0.55 * right, road_y(0.55 * right) - 0.12), 58.0 * unit, 34.0 * unit, base + 2));
    // Stores by the water, or by the square where there is none.
    let stores: Vec<Plot> = (0..w.config.stores.len())
        .map(|k| {
            let near = if harbour {
                at(right - 0.08, 0.40 + 0.18 * k as f32)
            } else {
                at(0.60 + 0.12 * k as f32, road_y(0.66) - 0.07)
            };
            ground.place(near, 62.0 * unit, 34.0 * unit, base + 10 + k)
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
                        Look::Farm => &[(0.10, 0.90), (0.50, 0.94), (0.14, 0.17), (0.88, 0.90), (0.66, 0.15)],
                        Look::Pasture => &[(0.80, 0.16), (0.12, 0.78), (0.36, 0.14), (0.90, 0.80)],
                        Look::Woodcutter | Look::Trapper => &[(0.92, 0.17), (0.04, 0.42), (0.78, 0.13), (0.04, 0.16)],
                        Look::Mine => &[(0.05, 0.14), (0.24, 0.12), (0.06, 0.34)],
                        Look::Fishery | Look::Saltpan => &[(0.93, 0.28), (0.93, 0.86), (0.93, 0.14), (0.86, 0.72)],
                        Look::Furnace => &[(0.12, 0.34), (0.72, 0.24), (0.06, 0.56)],
                        Look::Bakery => &[(0.22, 0.50), (0.56, 0.72), (0.12, 0.70), (0.50, 0.42), (0.72, 0.50)],
                        _ => &[(0.62, 0.45), (0.14, 0.46), (0.52, 0.85), (0.44, 0.30), (0.28, 0.82)],
                    };
                    let (x, y) = spots[pick % spots.len()];
                    let near = at(x * right.min(1.0), y);
                    let (bw, bd) = match look {
                        Look::Farm | Look::Saltpan | Look::Pasture => (84.0, 58.0),
                        Look::Woodcutter => (52.0, 36.0),
                        _ => (44.0, 32.0),
                    };
                    // A workshop with room for more is drawn larger.
                    let grown = if w.config.labour.shop_hands > 0.0 {
                        ((w.places(s, k) / w.config.labour.shop_hands).sqrt() as f32).clamp(0.8, 1.3)
                    } else {
                        1.0
                    };
                    ground.place(near, bw * grown * unit, bd * grown * unit, base + 100 + site.recipe * 10 + nth * 3 + i)
                })
                .collect()
        })
        .collect();

    // Houses stand in rows along the streets, filling out from the square.
    let wanted = houses(w, s).0;
    let heart = paved.center();
    let mut fronts: Vec<(f32, Pos2)> = Vec::new();
    for y in [at(0.0, 0.40).y, at(0.0, road_y(0.36 * right)).y, at(0.0, 0.80).y] {
        for off in [-13.0, 34.0, -42.0, 63.0] {
            for i in 0..220 {
                let p = Pos2::new(area.left() + 24.0 * unit + i as f32 * 4.0 * unit, y + off * unit);
                if p.x > at(0.78 * right, 0.0).x {
                    break;
                }
                let d = Vec2::new(p.x - heart.x, (p.y - heart.y) * 1.6).length();
                fronts.push((d, p));
            }
        }
    }
    fronts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut homes: Vec<Plot> = Vec::new();
    for &(_, near) in &fronts {
        if homes.len() == wanted {
            break;
        }
        let (bw, bd) = (25.0 * unit, 19.0 * unit);
        let r = Ground::footprint(near, bw, bd).shrink2(Vec2::new(1.5 * unit, 1.0));
        if ground.free(r) {
            ground.taken.push(r);
            homes.push(Plot { at: near, w: bw, d: bd, seed: base + 1000 + homes.len() });
        }
    }
    while homes.len() < wanted {
        let n = homes.len();
        let near = at(0.1 + 0.65 * luck(n, 13) * right, 0.2 + 0.7 * luck(n, 14));
        homes.push(ground.place(near, 24.0 * unit, 18.0 * unit, base + 3000 + n));
    }

    // A wall about a great town, open wherever a way or a building is in the way.
    let mut walls = Vec::new();
    let mut towers = Vec::new();
    if walled(w, s) {
        let mut round = Rect::from_min_max(church.at, church.at);
        for plot in &homes {
            round.extend_with(plot.at - Vec2::new(0.0, plot.w));
            round.extend_with(plot.at);
        }
        let round = round
            .expand2(Vec2::new(28.0, 18.0) * unit)
            .intersect(Rect::from_min_max(at(0.02, 0.17), at(right - 0.03, 0.96)));
        let clear = |p: Pos2, ground: &Ground| {
            !ground.taken.iter().any(|t| t.contains(p)) && !ground.lines.iter().any(|&(q, half)| q.distance(p) < half + 6.0 * unit)
        };
        let corners = [round.left_top(), round.right_top(), round.right_bottom(), round.left_bottom()];
        for k in 0..4 {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            let n = (a.distance(b) / (15.0 * unit)).ceil().max(1.0) as usize;
            for i in 0..n {
                let (from, to) = (a.lerp(b, i as f32 / n as f32), a.lerp(b, (i + 1) as f32 / n as f32));
                if clear(from.lerp(to, 0.5), &ground) {
                    walls.push((from, to));
                }
                if i % 9 == 0 && clear(from, &ground) {
                    towers.push(from);
                }
            }
        }
        for &(from, to) in &walls {
            ground.taken.push(Rect::from_two_pos(from, to).expand(5.0 * unit));
        }
    }

    // Trees wherever nothing else is.
    let mut trees = Vec::new();
    for i in 0..260 {
        let p = at(luck(i, 15), 0.12 + 0.87 * luck(i, 16));
        let size = (7.0 + 7.0 * luck(i, 17)) * unit;
        let r = Rect::from_center_size(p - Vec2::new(0.0, size), Vec2::splat(size * 1.6));
        // Thickest at the edges of the town.
        if p.distance(heart) > area.width() * 0.22 * luck(i, 18) + 60.0 * unit && ground.free(r) {
            ground.taken.push(r.shrink(size * 0.4));
            trees.push((p, size));
        }
    }

    Plan { area, unit, harbour, shore, road, lanes, square, piers, church, hall, stores, sites, houses: homes, trees, yard, walls, towers }
}
