//! Generated terrain, where towns arise on it, and routes between them.


use crate::config::{Config, Land, Roads, Transport};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

/// Tiles a town can work in each direction.
pub const REACH: i64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Terrain {
    Sea,
    River,
    Plain,
    Fertile,
    Forest,
    Hills,
    Mountain,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Map {
    pub width: usize,
    pub height: usize,
    tiles: Vec<Terrain>,
    /// Recent land journeys over each tile.
    pub traffic: Vec<f64>,
    /// 0 open country, 1 track, 2 road.
    road: Vec<u8>,
}

/// Smooth random values in [0, 1], `scale` tiles between control points.
fn noise(rng: &mut Rng, width: usize, height: usize, scale: usize) -> Vec<f64> {
    let (gw, gh) = (width / scale + 2, height / scale + 2);
    let grid: Vec<f64> = (0..gw * gh).map(|_| rng.unit()).collect();
    (0..width * height)
        .map(|i| {
            let (x, y) = (i % width, i / width);
            let (gx, gy) = (x / scale, y / scale);
            let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
            let fx = smooth((x % scale) as f64 / scale as f64);
            let fy = smooth((y % scale) as f64 / scale as f64);
            let at = |dx: usize, dy: usize| grid[(gy + dy) * gw + gx + dx];
            let top = at(0, 0) * (1.0 - fx) + at(1, 0) * fx;
            let bottom = at(0, 1) * (1.0 - fx) + at(1, 1) * fx;
            top * (1.0 - fy) + bottom * fy
        })
        .collect()
}

impl Map {
    /// A sea to the west, land rising eastward, and rivers running down to the
    /// coast.
    pub fn generate(width: usize, height: usize, land: &Land, rng: &mut Rng) -> Map {
        let broad = noise(rng, width, height, 12);
        let fine = noise(rng, width, height, 5);
        let woods = noise(rng, width, height, 7);
        let shore = noise(rng, width, height, 9);
        // Only drawn where wanted, so that other maps stay as they were.
        let pools = (land.lakes > 0.0).then(|| noise(rng, width, height, 4));
        let south = (land.sea_south > 0.0).then(|| noise(rng, width, height, 9));
        let mut tiles = vec![Terrain::Plain; width * height];
        let elevation: Vec<f64> = (0..width * height)
            .map(|i| {
                let east = (i % width) as f64 / width as f64;
                0.45 * east + 0.4 * broad[i] + 0.25 * fine[i]
            })
            .collect();
        for i in 0..width * height {
            let (x, y) = (i % width, i / width);
            let coast = width as f64 * (land.sea_west - 0.1 + 0.2 * shore[y * width]).max(0.0);
            let below = south.as_ref().map_or(0.0, |n| height as f64 * (land.sea_south * 2.0 * n[x]));
            tiles[i] = if (x as f64) < coast || ((height - 1 - y) as f64) < below {
                Terrain::Sea
            } else if pools.as_ref().is_some_and(|n| n[i] < land.lakes) {
                // Lakes are fresh water, fished and sailed as rivers are.
                Terrain::River
            } else if elevation[i] > land.mountains {
                Terrain::Mountain
            } else if elevation[i] > land.hills {
                Terrain::Hills
            } else if woods[i] > land.forest_from {
                Terrain::Forest
            } else {
                Terrain::Plain
            };
        }
        let mut map = Map {
            width,
            height,
            tiles,
            traffic: vec![0.0; width * height],
            road: vec![0; width * height],
        };
        for river in 0..land.rivers {
            let band = height / land.rivers;
            let y = river * band + rng.below(band);
            map.carve_river(y, &elevation, land.cleared_shores, rng);
        }
        if land.cleared_shores {
            // The low ground near any water, lake, river or coast, is farmed.
            let wet: Vec<bool> = map.tiles.iter().map(|t| matches!(t, Terrain::Sea | Terrain::River)).collect();
            for i in 0..width * height {
                let open = matches!(map.tiles[i], Terrain::Plain | Terrain::Forest);
                let (x, y) = map.xy(i);
                let near = || (-2..=2).any(|dy| (-2..=2).any(|dx| map.index(x + dx, y + dy).is_some_and(|j| wet[j])));
                if open && elevation[i] < 0.6 && fine[i] < 0.6 && near() {
                    map.tiles[i] = Terrain::Fertile;
                }
            }
        }
        map
    }

    /// Steps along the rivers from the sea to each tile of them.
    fn river_distance(&self) -> Vec<u32> {
        let mut far = vec![u32::MAX; self.tiles.len()];
        let mut queue: std::collections::VecDeque<usize> = (0..self.tiles.len()).filter(|&i| self.tiles[i] == Terrain::Sea).collect();
        queue.iter().for_each(|&i| far[i] = 0);
        while let Some(i) = queue.pop_front() {
            let (x, y) = self.xy(i);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                if let Some(j) = self.index(x + dx, y + dy) {
                    if self.tiles[j] == Terrain::River && far[j] == u32::MAX {
                        far[j] = far[i] + 1;
                        queue.push_back(j);
                    }
                }
            }
        }
        far
    }

    /// Flows west from the uplands, taking the lower way, until it meets water.
    fn carve_river(&mut self, mut y: usize, elevation: &[f64], clears: bool, rng: &mut Rng) {
        let mut x = self.width - 2 - rng.below(self.width / 6);
        loop {
            let i = y * self.width + x;
            if matches!(self.tiles[i], Terrain::Sea | Terrain::River) || x == 0 {
                return;
            }
            self.tiles[i] = Terrain::River;
            for (dx, dy) in [(0i64, 2i64), (0, -2), (1, 1), (-1, -1), (0, 1), (0, -1)] {
                if let Some(j) = self.index(x as i64 + dx, y as i64 + dy) {
                    let open = self.tiles[j] == Terrain::Plain || (clears && self.tiles[j] == Terrain::Forest);
                    if open && elevation[j] < 0.55 {
                        self.tiles[j] = Terrain::Fertile;
                    }
                }
            }
            // Turning is a separate step, so the river has no diagonal gaps.
            let turn = [y.saturating_sub(1), (y + 1).min(self.height - 1)]
                .into_iter()
                .filter(|&ny| ny != y && self.tiles[ny * self.width + x] != Terrain::River)
                .min_by(|&a, &b| elevation[a * self.width + x].total_cmp(&elevation[b * self.width + x]));
            match turn {
                Some(ny) if rng.unit() < 0.35 => y = ny,
                _ => x -= 1,
            }
        }
    }

    pub fn index(&self, x: i64, y: i64) -> Option<usize> {
        let inside = x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height;
        inside.then(|| y as usize * self.width + x as usize)
    }

    pub fn at(&self, i: usize) -> Terrain {
        self.tiles[i]
    }

    pub fn road(&self, i: usize) -> u8 {
        self.road[i]
    }

    /// Makes or abandons ways to match the traffic. A way is kept until
    /// traffic falls well below what it took to make it, so it does not
    /// flicker. Returns whether anything changed.
    pub fn rebuild_roads(&mut self, roads: &Roads) -> bool {
        let needed = [roads.track_traffic, roads.road_traffic];
        let mut changed = false;
        for (level, &heat) in self.road.iter_mut().zip(&self.traffic) {
            let made = |share: f64| needed.iter().filter(|&&n| heat >= n * share).count() as u8;
            let next = made(1.0).max((*level).min(made(0.5)));
            changed |= next != *level;
            *level = next;
        }
        changed
    }

    pub fn xy(&self, i: usize) -> (i64, i64) {
        ((i % self.width) as i64, (i / self.width) as i64)
    }

    /// Terrain of every tile within reach of a town.
    pub fn around(&self, i: usize) -> impl Iterator<Item = Terrain> + '_ {
        let (x, y) = self.xy(i);
        (-REACH..=REACH)
            .flat_map(move |dy| (-REACH..=REACH).map(move |dx| (x + dx, y + dy)))
            .filter_map(|(x, y)| self.index(x, y))
            .map(|j| self.tiles[j])
    }

    pub fn neighbours(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = self.xy(i);
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .filter_map(move |(dx, dy)| self.index(x + dx, y + dy))
    }

    /// How attractive a tile is to settle: water, good soil and varied land.
    pub(crate) fn appeal(&self, i: usize) -> f64 {
        if matches!(self.tiles[i], Terrain::Sea | Terrain::River | Terrain::Mountain) {
            return 0.0;
        }
        let by = |t| self.neighbours(i).any(|j| self.tiles[j] == t);
        let mut score = 1.0;
        if by(Terrain::River) {
            score += 4.0;
        }
        if by(Terrain::Sea) {
            score += 3.0;
        }
        let near: Vec<Terrain> = self.around(i).collect();
        let count = |t| near.iter().filter(|&&n| n == t).count() as f64;
        // A river mouth: river and sea both close by.
        if count(Terrain::River) > 0.0 && count(Terrain::Sea) > 0.0 {
            score += 4.0;
        }
        score += count(Terrain::Fertile).min(12.0) * 0.25;
        for t in [Terrain::Forest, Terrain::Hills, Terrain::Mountain] {
            score += count(t).min(6.0) * 0.1;
        }
        score
    }

    /// Picks town sites. Every land-based industry gets at least one town that
    /// can work it, then the most attractive remaining places are filled.
    pub fn sites(&self, config: &Config, rng: &mut Rng) -> Vec<usize> {
        let n = config.map.settlements;
        let mut ranked: Vec<(f64, usize)> = (0..self.tiles.len())
            .map(|i| (self.appeal(i) + rng.unit() * 0.5, i))
            .filter(|&(_, i)| self.appeal(i) > 0.0)
            .collect();
        // Nobody settles where there is nothing to eat.
        let smallest = config.map.ranks.iter().map(|r| r.population[0]).min().unwrap_or(config.map.population[0]);
        let need = config.map.food_land * f64::from(smallest);
        if need > 0.0 {
            let meals = |i: usize| -> f64 {
                config
                    .recipes
                    .iter()
                    .filter_map(|r| {
                        let food = config.goods.iter().find(|g| g.name == r.output)?.food;
                        let year = if config.map.winter_food { 1.0 - 0.5 * (1.0 - r.winter) * config.seasons.depth } else { 1.0 };
                        (food > 0.0).then(|| year * food * self.around(i).filter_map(|t| r.land.get(&t)).sum::<f64>())
                    })
                    .sum()
            };
            // Where too few places could feed anyone, all are taken as they come.
            if ranked.iter().filter(|x| meals(x.1) >= need).count() >= n {
                ranked.retain(|&(_, i)| meals(i) >= need);
            }
        }
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));

        // Spread towns out, relaxing the spacing if the map is crowded.
        let mut spacing = ((self.width * self.height) as f64 / n as f64).sqrt() * 0.7;
        let mut chosen: Vec<usize> = Vec::new();
        while chosen.len() < n && spacing >= 1.0 {
            let clear = |chosen: &[usize], i: usize| {
                let (x, y) = self.xy(i);
                chosen.iter().all(|&c| {
                    let (cx, cy) = self.xy(c);
                    (((x - cx).pow(2) + (y - cy).pow(2)) as f64).sqrt() >= spacing
                })
            };
            for recipe in config.recipes.iter().filter(|r| !r.land.is_empty()) {
                let yields = |i: usize| -> f64 {
                    self.around(i).filter_map(|t| recipe.land.get(&t)).sum()
                };
                let enough = 20.0 * recipe.per_head;
                if chosen.len() < n && !chosen.iter().any(|&c| yields(c) >= enough) {
                    if let Some(&(_, i)) =
                        ranked.iter().find(|&&(_, i)| yields(i) >= enough && clear(&chosen, i))
                    {
                        chosen.push(i);
                    }
                }
            }
            for &(_, i) in &ranked {
                if chosen.len() < n && clear(&chosen, i) {
                    chosen.push(i);
                }
            }
            spacing *= 0.8;
        }
        chosen
    }

    /// What stepping onto each tile costs, in metres of open going, or None
    /// where this transport cannot go.
    fn steps(&self, transport: &Transport, roads: &Roads, km: f64) -> Vec<Option<u64>> {
        self.tiles
            .iter()
            .zip(&self.road)
            .map(|(tile, &road)| {
                let way = match road {
                    // Nor does a worn road help a boat or a train.
                    _ if transport.quay || transport.needs.is_some() => 1.0,
                    0 => 1.0,
                    1 => roads.track_cost,
                    _ => roads.road_cost,
                };
                // Whole metres, so that ties break the same way everywhere.
                transport.cost.get(tile).map(|&cost| (cost * way * km * 1000.0) as u64)
            })
            .collect()
    }

    /// Which stretch of joined-up ground each tile is part of, 0 for none, for a
    /// transport that takes a step onto any tile it can cross.
    fn lands(&self, steps: &[Option<u64>], near: &[[u32; 4]]) -> Vec<u32> {
        let mut land = vec![0; steps.len()];
        let (mut last, mut open) = (0, Vec::new());
        for i in 0..steps.len() {
            if land[i] != 0 || steps[i].is_none() {
                continue;
            }
            last += 1;
            land[i] = last;
            open.push(i);
            while let Some(i) = open.pop() {
                for j in near[i].iter().filter(|&&j| j != u32::MAX).map(|&j| j as usize) {
                    if land[j] == 0 && steps[j].is_some() {
                        land[j] = last;
                        open.push(j);
                    }
                }
            }
        }
        land
    }

    /// The ways out of each tile, with what each costs in whole metres: worked out
    /// once for a transport, as every search asks for them.
    fn ways(&self, transport: &Transport, km: f64, steps: &[Option<u64>], town: &[bool], near: &[[u32; 4]]) -> Vec<[Way; 4]> {
        // Along a river: how far each tile is from the sea, and what a step
        // down or up costs.
        let far = (transport.downstream != 1.0 || transport.upstream != 1.0).then(|| self.river_distance());
        let way = |i: usize, j: u32| {
            let none = Way { to: u32::MAX, step: 0, ashore: false };
            let Some(&stand) = steps.get(j as usize) else { return none };
            let to = j as usize;
            let (step, ashore) = match stand {
                Some(step) => (step, false),
                // The last step, from water onto the quay.
                None if transport.quay && town[to] => ((km * 1000.0) as u64, true),
                None => return none,
            };
            let step = match &far {
                Some(far) if self.tiles[i] == Terrain::River && matches!(self.tiles[to], Terrain::River | Terrain::Sea) && far[to] != far[i] => {
                    (step as f64 * if far[to] < far[i] { transport.downstream } else { transport.upstream }) as u64
                }
                _ => step,
            };
            Way { to: j, step: u32::try_from(step).expect("a step of less than four million km"), ashore }
        };
        near.iter().enumerate().map(|(i, near)| near.map(|j| way(i, j))).collect()
    }

    /// Cheapest way from a town to every other, as the tile each is reached from.
    ///
    /// Tiles wait in bins by their distance, each as wide as the shortest step.
    /// No step leads from a bin into the same one, so those in the nearest may
    /// be taken in any order, and nothing need be sorted. Of two ways as short,
    /// the one by the nearer tile counts, then the one by the lower number.
    fn spread(
        from: usize,
        quay: bool,
        ways: &[[Way; 4]],
        town: &[bool],
        // Once this many towns are reached there is nothing more to learn.
        mut unreached: usize,
        // Kept between searches, so that each need not ask for its own.
        best: &mut Vec<(u32, u32)>,
        bins: &mut Bins,
    ) {
        best.clear();
        best.resize(ways.len(), (u32::MAX, u32::MAX));
        best[from] = (0, from as u32);
        bins.waiting.iter_mut().for_each(Vec::clear);
        bins.waiting[0].push((0, from as u32));
        let (mut left, mut at, mut now) = (1, 0, Vec::new());
        while left > 0 && unreached > 0 {
            std::mem::swap(&mut now, &mut bins.waiting[at]);
            left -= now.len();
            for (so_far, i) in now.drain(..) {
                let i = i as usize;
                if so_far > best[i].0 {
                    continue;
                }
                if town[i] {
                    unreached -= 1;
                    if quay && i != from {
                        continue;
                    }
                }
                for way in &ways[i] {
                    if way.to == u32::MAX || way.ashore && i == from {
                        continue;
                    }
                    let next = so_far + way.step;
                    let there = best[way.to as usize];
                    if next < there.0 {
                        best[way.to as usize] = (next, i as u32);
                        let bin = (next / bins.width) as usize % bins.waiting.len();
                        bins.waiting[bin].push((next, way.to));
                        left += 1;
                    } else if next == there.0 && (so_far, i as u32) < (best[there.1 as usize].0, there.1) {
                        best[way.to as usize].1 = i as u32;
                    }
                }
            }
            std::mem::swap(&mut now, &mut bins.waiting[at]);
            at = (at + 1) % bins.waiting.len();
        }
    }
}

/// Tiles yet to be looked at in a search for the shortest ways, by distance.
struct Bins {
    width: u32,
    waiting: Vec<Vec<(u32, u32)>>,
}

impl Bins {
    fn for_ways(ways: &[[Way; 4]]) -> Bins {
        let steps = || ways.iter().flatten().filter(|w| w.to != u32::MAX).map(|w| w.step);
        let width = steps().min().unwrap_or(1).max(1);
        // Enough that the longest step does not come round to where it began.
        Bins { width, waiting: vec![Vec::new(); (steps().max().unwrap_or(1) / width) as usize + 2] }
    }
}

/// A step from a tile to one beside it.
#[derive(Clone, Copy)]
struct Way {
    to: u32,
    /// In metres of easy going.
    step: u32,
    /// From the water onto a quay.
    ashore: bool,
}

#[derive(Clone, Debug)]
pub struct Route {
    /// Whole days of travel.
    pub days: u32,
    /// The same without rounding up, for what a trip costs and earns where
    /// `sub_day_routes` is set.
    pub span: f64,
    /// Tiles passed through, from start to end.
    pub path: Vec<usize>,
    /// Share of those tiles with a track or road, when the route was found.
    pub worn_share: f64,
}

/// Routes between every pair of towns, worked out once and looked up after.
#[derive(Clone)]
pub struct Routes {
    towns: usize,
    routes: Vec<Option<Route>>,
    /// Towns this transport can call at.
    pub(crate) open: Vec<bool>,
}

impl Routes {
    pub fn new(
        map: &Map,
        sites: &[usize],
        transport: &Transport,
        roads: &Roads,
        km_per_tile: f64,
    ) -> Routes {
        let towns = sites.len();
        let mut routes = Vec::with_capacity(towns * towns);
        let mut spread = Vec::new();
        let steps = map.steps(transport, roads, km_per_tile);
        let near: Vec<[u32; 4]> = (0..map.tiles.len())
            .map(|i| {
                let mut near = [u32::MAX; 4];
                for (slot, j) in near.iter_mut().zip(map.neighbours(i)) {
                    *slot = j as u32;
                }
                near
            })
            .collect();
        let mut town = vec![false; map.tiles.len()];
        sites.iter().for_each(|&s| town[s] = true);
        let ways = map.ways(transport, km_per_tile, &steps, &town, &near);
        let mut bins = Bins::for_ways(&ways);
        let mut way = Vec::new();
        let land = (!transport.quay).then(|| map.lands(&steps, &near));
        for &from in sites {
            if !transport.quay && map.at(from) == Terrain::Sea {
                // A market abroad lies at sea: nobody walks ashore from it.
                routes.extend(sites.iter().map(|_| None));
                continue;
            }
            // Towns over the water are not waited for.
            let reachable = town.iter().enumerate().filter(|&(to, &town)| town && match &land {
                Some(land) => to == from || near[from].iter().any(|&j| j != u32::MAX && land[j as usize] != 0 && land[j as usize] == land[to]),
                None => true,
            });
            let reachable = reachable.count();
            Map::spread(from, transport.quay, &ways, &town, reachable, &mut spread, &mut bins);
            for &to in sites {
                if from == to || spread[to].0 == u32::MAX {
                    routes.push(None);
                    continue;
                }
                way.clear();
                way.push(to);
                let mut i = to;
                while i != from {
                    i = spread[i].1 as usize;
                    way.push(i);
                }
                let path: Vec<usize> = way.iter().rev().copied().collect();
                let km = spread[to].0 as f64 / 1000.0;
                let days = (km / transport.km_per_day).ceil().max(1.0) as u32;
                let span = (km / transport.km_per_day).max(0.15);
                let worn = path.iter().filter(|&&t| map.road(t) > 0).count();
                let worn_share = worn as f64 / path.len().max(1) as f64;
                routes.push(Some(Route { days, span, path, worn_share }));
            }
        }
        Routes { towns, routes, open: vec![true; towns] }
    }

    /// Counts again how much of each way is worn, for a transport whose ways
    /// the roads do not move.
    pub(crate) fn recount_worn(&mut self, map: &Map) {
        for route in self.routes.iter_mut().flatten() {
            let worn = route.path.iter().filter(|&&t| map.road(t) > 0).count();
            route.worn_share = worn as f64 / route.path.len().max(1) as f64;
        }
    }

    /// Adds the days at sea beyond the map's edge to places that lie abroad.
    pub(crate) fn farther(mut self, away: &[u32]) -> Routes {
        for (k, route) in self.routes.iter_mut().enumerate() {
            if let Some(route) = route {
                let extra = away[k / self.towns] + away[k % self.towns];
                route.days += extra;
                route.span += f64::from(extra);
            }
        }
        self
    }

    /// Leaves no way between these two.
    pub(crate) fn close(&mut self, a: usize, b: usize) {
        self.routes[a * self.towns + b] = None;
        self.routes[b * self.towns + a] = None;
    }

    pub fn get(&self, from: usize, to: usize) -> Option<&Route> {
        self.routes[from * self.towns + to].as_ref().filter(|_| self.open[from] && self.open[to])
    }
}
