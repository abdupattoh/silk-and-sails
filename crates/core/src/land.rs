//! Whose land is whose, and what it is worth from where its owners' market is.
//! With `[haulage]` set, each tile is worked by the town that can reach it
//! soonest, and what it yields must be carried there: heavy or perishable goods
//! lose most on the way. Farmsteads stand on the land, so no one is charged for
//! walking out to it each day. Without the setting, every town counts all the
//! land in its square.

use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::config::Config;
use crate::map::{Map, Terrain, REACH};
use crate::measures::{branch, Branch};
use crate::World;

/// Land with fewer hands than this, over the first year's, wins them no more:
/// the plague left England with 1.9 of 4.8 million people, and nothing emptier
/// was measured. [ref: broadberry-population]
const EMPTIEST: f64 = 0.4;

/// What one town's land yields of each recipe.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Holding {
    /// Most its land can deliver to market in a day.
    pub land: Vec<f64>,
    /// Share of a hand's output that reaches market, on the tiles in use.
    pub near: Vec<f64>,
    /// Tiles held.
    pub tiles: Vec<usize>,
}

/// People of one town living out on a tile they work.
#[derive(Clone, Copy, Debug)]
pub struct Farmstead {
    pub town: usize,
    pub tile: usize,
    pub people: f64,
}

/// Days of haulage from a town to each tile of its square.
pub(crate) fn walk(config: &Config, map: &Map, from: usize) -> Vec<(usize, f64)> {
    let Some(h) = &config.haulage else { return Vec::new() };
    let (x0, y0) = map.xy(from);
    let reach = if h.reach_tiles > 0 { i64::from(h.reach_tiles) } else { REACH };
    let mut best = vec![(from, 0.0)];
    let mut queue = BinaryHeap::from([Reverse((0u64, from))]);
    while let Some(Reverse((so_far, i))) = queue.pop() {
        if best.iter().any(|&(j, d)| j == i && so_far > micro(d)) {
            continue;
        }
        let here = so_far as f64 / 1e6;
        for j in map.neighbours(i) {
            let (x, y) = map.xy(j);
            if (x - x0).abs() > reach || (y - y0).abs() > reach {
                continue;
            }
            let Some(&cost) = h.cost.get(&map.at(j)) else { continue };
            let worn = match map.road(j) {
                0 => 1.0,
                1 => config.roads.track_cost,
                _ => config.roads.road_cost,
            };
            let days = here + cost * worn * config.map.km_per_tile / h.km_per_day;
            match best.iter_mut().find(|x| x.0 == j) {
                Some(known) if known.1 <= days => continue,
                Some(known) => known.1 = days,
                None => best.push((j, days)),
            }
            queue.push(Reverse((micro(days), j)));
        }
    }
    best
}

fn micro(days: f64) -> u64 {
    (days * 1e6).round() as u64
}

/// What the tiles given, each so many days off, are worth to a town.
pub(crate) fn holding(config: &Config, map: &Map, tiles: &[(usize, f64)], population: u32) -> Holding {
    let haul = config.haulage.as_ref().map_or(0.0, |h| h.haul);
    let mut land = Vec::with_capacity(config.recipes.len());
    let mut near = Vec::with_capacity(config.recipes.len());
    let mut plots: Vec<(f64, f64)> = Vec::new();
    for recipe in &config.recipes {
        let good = &config.goods[recipe.output_id];
        plots.clear();
        plots.extend(tiles.iter().filter_map(|&(i, days)| {
            let worth = *recipe.land.get(&map.at(i))?;
            let kept = (1.0 - good.spoil).powf(days) / (1.0 + haul * good.bulk * days);
            Some((kept, worth))
        }));
        // The best first: hands take up no more than they need.
        plots.sort_by(|a, b| b.0.total_cmp(&a.0));
        land.push(plots.iter().map(|&(kept, worth)| kept * worth).sum());
        let wanted = recipe.per_head * f64::from(population);
        let (mut used, mut got) = (0.0, 0.0);
        for &(kept, worth) in &plots {
            let take = worth.min(wanted - used).max(0.0);
            used += take;
            got += take * kept;
        }
        near.push(if used > 0.0 { got / used } else { plots.first().map_or(1.0, |p| p.0) });
    }
    Holding { land, near, tiles: tiles.iter().map(|t| t.0).collect() }
}

/// Every town's holding, and how many days each tile lies from whoever holds
/// it. `towns` gives each one's tile and people; a town with nobody holds
/// nothing.
pub(crate) fn share(config: &Config, map: &Map, towns: &[(usize, u32)]) -> (Vec<Holding>, Vec<f64>) {
    if config.haulage.is_none() {
        let all = towns
            .iter()
            .map(|&(tile, population)| {
                let all: Vec<(usize, f64)> = square(map, tile).map(|i| (i, 0.0)).collect();
                holding(config, map, &all, population)
            })
            .collect();
        return (all, Vec::new());
    }
    let mut owner = vec![(f64::MAX, usize::MAX); map.width * map.height];
    for (s, &(tile, population)) in towns.iter().enumerate() {
        if population == 0 {
            continue;
        }
        for (i, days) in walk(config, map, tile) {
            if days < owner[i].0 {
                owner[i] = (days, s);
            }
        }
    }
    let mut held = vec![Vec::new(); towns.len()];
    for (i, &(days, s)) in owner.iter().enumerate() {
        if s != usize::MAX {
            held[s].push((i, days));
        }
    }
    let held = held.iter().zip(towns).map(|(tiles, &(_, population))| holding(config, map, tiles, population)).collect();
    (held, owner.into_iter().map(|x| x.0).collect())
}

fn square(map: &Map, tile: usize) -> impl Iterator<Item = usize> + '_ {
    let (x, y) = map.xy(tile);
    (-REACH..=REACH)
        .flat_map(move |dy| (-REACH..=REACH).map(move |dx| (x + dx, y + dy)))
        .filter_map(|(x, y)| map.index(x, y))
}

impl World {
    /// Where those who work the land live: on the tiles their town holds,
    /// nearest first, as many as its workshops there have room for. Fishing is
    /// done from the town, so nobody lives on water. Without haulage the land
    /// is not held in one pair of hands, and the nearest town is taken.
    pub fn farmsteads(&self) -> Vec<Farmstead> {
        // How far each tile is from the town it belongs with, and which.
        let mut owner = vec![(f64::MAX, usize::MAX); self.map.width * self.map.height];
        for (s, town) in self.settlements.iter().enumerate() {
            if town.outside.is_some() || town.population == 0 {
                continue;
            }
            if self.config.haulage.is_some() {
                for &i in &self.holdings[s].tiles {
                    owner[i] = (self.tile_days[i], s);
                }
                continue;
            }
            let (x0, y0) = self.map.xy(town.tile);
            for i in square(&self.map, town.tile) {
                let (x, y) = self.map.xy(i);
                let far = ((x - x0).pow(2) + (y - y0).pow(2)) as f64;
                if far < owner[i].0 {
                    owner[i] = (far, s);
                }
            }
        }
        let mut held: Vec<Vec<usize>> = vec![Vec::new(); self.settlements.len()];
        for (i, &(_, s)) in owner.iter().enumerate() {
            if s != usize::MAX && !matches!(self.map.at(i), Terrain::Sea | Terrain::River) && i != self.settlements[s].tile {
                held[s].push(i);
            }
        }
        let mut homes = Vec::new();
        for (s, tiles) in held.iter_mut().enumerate() {
            if tiles.is_empty() {
                continue;
            }
            tiles.sort_by(|&a, &b| owner[a].0.total_cmp(&owner[b].0).then(a.cmp(&b)));
            let town = &self.settlements[s];
            for (r, recipe) in self.config.recipes.iter().enumerate().filter(|x| !x.1.land.is_empty()) {
                let (mut people, mut room) = (0.0, 0.0);
                for (w, site) in town.sites.iter().enumerate().filter(|x| x.1.recipe == r) {
                    people += town.groups[w].people;
                    room += site.capacity;
                }
                let mut left = room;
                let used: Vec<(usize, f64)> = tiles
                    .iter()
                    .filter_map(|&i| {
                        let worth = recipe.land.get(&self.map.at(i)).copied()?.min(left);
                        left -= worth;
                        (worth > 0.0).then_some((i, worth))
                    })
                    .collect();
                let all: f64 = used.iter().map(|x| x.1).sum();
                homes.extend(used.iter().map(|&(tile, worth)| Farmstead { town: s, tile, people: people * worth / all }));
            }
        }
        homes
    }

    /// Shares the land out afresh: roads wear in, towns come and go.
    pub(crate) fn share_land(&mut self) {
        let towns: Vec<(usize, u32)> = self
            .settlements
            .iter()
            .map(|s| (s.tile, if s.outside.is_some() { 0 } else { s.population }))
            .collect();
        (self.holdings, self.tile_days) = share(&self.config, &self.map, &towns);
        self.crowd_land();
    }

    /// More hands on the same ground win less each, and fewer win more.
    /// [ref: bouscasse-2025, page 869]
    fn crowd_land(&mut self) {
        let weight = self.config.labour.land_weight;
        // Trades find their hands in the first year.
        if weight <= 0.0 || self.day < 365 {
            return;
        }
        let dry = |t: Terrain| !matches!(t, Terrain::Sea | Terrain::River);
        let recipes = &self.config.recipes;
        let fields: Vec<usize> = (0..recipes.len()).filter(|&r| branch(&recipes[r]) == Branch::Farm && recipes[r].land.keys().any(|&t| dry(t))).collect();
        // Which work is told together: each on its own ground, or all on all of it.
        let by_ground = self.config.labour.crowd_by_ground;
        let sets: Vec<Vec<usize>> = if by_ground { fields.iter().map(|&r| vec![r]).collect() } else { vec![fields] };
        let mut first_hands = std::mem::take(&mut self.first_hands);
        first_hands.resize(sets.len(), Vec::new());
        for (set, firsts) in sets.iter().zip(&mut first_hands) {
            let now: Vec<[f64; 2]> = (0..self.settlements.len())
                .map(|s| {
                    let sites = &self.settlements[s].sites;
                    let hands = (0..sites.len().min(self.settlements[s].groups.len())).filter(|&w| set.contains(&sites[w].recipe)).map(|w| self.workers(s, w)).sum();
                    let ground = |i: &&usize| {
                        let t = self.map.at(**i);
                        dry(t) && (!by_ground || self.config.recipes[set[0]].land.contains_key(&t))
                    };
                    [hands, self.holdings[s].tiles.iter().filter(ground).count() as f64]
                })
                .collect();
            let each = |[hands, tiles]: [f64; 2]| if tiles > 0.0 { hands / tiles } else { 0.0 };
            if firsts.is_empty() {
                let all = now.iter().fold([0.0; 2], |a, b| [a[0] + b[0], a[1] + b[1]]);
                *firsts = now.iter().map(|&x| each(x)).chain([each(all)]).collect();
            }
            let usual = firsts[firsts.len() - 1];
            // Towns founded since are held against the ground of all.
            let since = self.settlements.len() + 1 - firsts.len();
            firsts.extend(std::iter::repeat_n(usual, since));
            for (s, &now) in now.iter().enumerate() {
                // A town being founded has no trades yet.
                if self.settlements[s].groups.is_empty() {
                    continue;
                }
                let first = if firsts[s] > 0.0 { firsts[s] } else { usual };
                if first <= 0.0 {
                    continue;
                }
                let worth = (each(now) / first).max(EMPTIEST).powf(-weight);
                for &r in set {
                    self.holdings[s].near[r] *= worth;
                }
            }
        }
        self.first_hands = first_hands;
    }

    /// What a new town at this tile would win of the land about it.
    pub(crate) fn open_land(&self, tile: usize, population: u32) -> Holding {
        if self.config.haulage.is_none() {
            let all: Vec<(usize, f64)> = square(&self.map, tile).map(|i| (i, 0.0)).collect();
            return holding(&self.config, &self.map, &all, population);
        }
        let won: Vec<(usize, f64)> = walk(&self.config, &self.map, tile).into_iter().filter(|&(i, days)| days < self.tile_days[i]).collect();
        holding(&self.config, &self.map, &won, population)
    }
}
