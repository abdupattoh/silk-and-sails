//! New settlements. Now and then a party with coin enough leaves a town to
//! settle good land by water. They pay for the road, build their own houses and
//! set up their own workshops, so no coin appears or vanishes.

use crate::{beats, industries, name, reserve, targets, Report, Routes, Settlement, Site, World};

impl World {
    /// Each large enough town may send a party out; hungry ones sooner.
    pub(crate) fn consider_founding(&mut self) {
        let f = self.config.founding.clone();
        for from in 0..self.settlements.len() {
            if self.settlements.len() >= f.max_towns {
                return;
            }
            let town = &self.settlements[from];
            if town.population < f.min_town {
                continue;
            }
            let hungry = town.comfort < self.config.people.content;
            let chance = f.chance * if hungry { f.hungry_times } else { 1.0 };
            if self.rng.unit() < chance {
                self.try_found(from);
            }
        }
    }

    /// The best place for a party from `from`: water and good soil, land that
    /// can feed them, room from other towns, and not too far.
    fn best_site(&self, from: usize) -> Option<(usize, f64)> {
        let f = &self.config.founding;
        let meals: f64 = self.config.tiers.iter().map(|t| t.share * t.meals).sum::<f64>()
            * f64::from(f.party);
        let (x0, y0) = self.map.xy(self.settlements[from].tile);
        let apart = |a: (i64, i64), b: (i64, i64)| (((a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)) as f64).sqrt();
        // Goods that are eaten, or go into something eaten.
        let feeds = |good: &str| {
            self.config.goods.iter().any(|g| g.name == good && g.food > 0.0)
                || self.config.recipes.iter().any(|r| {
                    r.inputs.contains_key(good)
                        && self.config.goods.iter().any(|g| g.name == r.output && g.food > 0.0)
                })
        };
        let mut best: Option<(f64, usize, f64)> = None;
        for tile in 0..self.map.width * self.map.height {
            let appeal = self.map.appeal(tile);
            let at = self.map.xy(tile);
            let far = apart((x0, y0), at);
            if appeal <= 0.0 || far > f.range_tiles {
                continue;
            }
            if self.settlements.iter().any(|s| apart(self.map.xy(s.tile), at) < f.spacing_tiles) {
                continue;
            }
            let food: f64 = industries(&self.config, &self.map, tile, f.party)
                .iter()
                .filter(|&&(r, _)| {
                    let recipe = &self.config.recipes[r];
                    !recipe.land.is_empty() && feeds(&recipe.output)
                })
                .map(|&(_, capacity)| capacity)
                .sum();
            let score = appeal / (1.0 + far / f.range_tiles);
            if food >= meals * f.food_margin && score > best.map_or(0.0, |b| b.0) {
                best = Some((score, tile, far));
            }
        }
        best.map(|(_, tile, far)| (tile, far))
    }

    fn try_found(&mut self, from: usize) {
        let Some((tile, far)) = self.best_site(from) else { return };
        let (f, p) = (self.config.founding.clone(), self.config.people.clone());
        let party = f.party.min(self.settlements[from].population);
        let movers = f64::from(party);
        let town = &self.settlements[from];
        let purse = town.household_cash / f64::from(town.population) * movers;
        let walk = far * self.config.map.km_per_tile / self.config.transports[0].km_per_day;
        let journey = walk.ceil() * p.travel_cost_per_day * movers;
        let works = industries(&self.config, &self.map, tile, party);
        let reserves: Vec<f64> = works.iter().map(|&(r, c)| reserve(&self.config, r, c)).collect();
        let tools: f64 = reserves.iter().sum();
        // Houses cost their labour, not coin: the party builds its own.
        if purse < journey + tools + f.coin_per_head * movers {
            return;
        }
        let carried = purse - journey;
        // Provisions are bought at home; the rest goes with them.
        self.settlements[from].household_cash -= carried;
        self.settlements[from].population -= party;
        self.settlements[from].moved_out += party;

        let goods = self.config.goods.len();
        let id = self.settlements.len();
        let comfort = self.settlements[from].comfort;
        self.settlements.push(Settlement {
            name: name(id),
            tile,
            population: party,
            founders: 0,
            reference_people: party,
            founded: self.day,
            comfort,
            houses: (movers / p.house_size).ceil(),
            tax_paid: 0.0,
            relief_got: 0.0,
            born: 0,
            died: 0,
            moved_in: party,
            moved_out: 0,
            birth_due: 0.0,
            death_due: 0.0,
            stock: vec![0.0; goods],
            target: targets(&self.config, party, &works),
            space: self.config.stores.iter().map(|k| k.room(party)).collect(),
            daily: vec![0.0; goods],
            used: vec![true; goods],
            made_here: vec![true; goods],
            opening_money: carried,
            market_float: self.config.market.market_coin_per_head * movers,
            // The new market starts on credit.
            market_cash: 0.0,
            household_cash: carried - tools,
            sites: works
                .iter()
                .zip(&reserves)
                .map(|(&(recipe, capacity), &cash)| Site {
                    recipe,
                    capacity,
                    level: 0.5,
                    cash,
                    made: 0.0,
                    natural: capacity,
                })
                .collect(),
            // Room for a market and quay that others can come to.
            stalls: (party / self.config.market.people_per_stall).max(self.config.market.min_stalls),
            berths: (party / self.config.market.people_per_berth).max(self.config.market.min_berths),
            stalls_used: 0,
            berths_used: 0,
            queued: 0,
            harbour: false,
            fed: 1.0,
            supplied: 1.0,
            missed_no_food: 0.0,
            missed_no_money: 0.0,
        });
        let text = format!("{} founded from {}", name(id), self.settlements[from].name);
        self.tell(text);
        self.retarget(id);
        self.join_network();
    }

    /// Routes, news and traders' rounds take in the newest town.
    fn join_network(&mut self) {
        let sites: Vec<usize> = self.settlements.iter().map(|s| s.tile).collect();
        let towns = sites.len();
        let km = self.config.map.km_per_tile;
        self.routes = self
            .config
            .transports
            .iter()
            .map(|t| Routes::new(&self.map, &sites, t, &self.config.roads, km))
            .collect();
        for (m, _) in self.config.transports.iter().enumerate().filter(|(_, t)| t.quay) {
            for (s, town) in self.settlements.iter_mut().enumerate() {
                town.harbour |= (0..towns).any(|to| self.routes[m].get(s, to).is_some());
            }
        }
        let unheard = Report {
            prices: self.config.goods.iter().map(|g| g.base_price).collect(),
            day: 0,
        };
        for row in &mut self.gossip {
            row.push(unheard.clone());
        }
        self.gossip.push(vec![unheard; towns]);
        self.beats = beats(&self.routes, towns, self.config.traders.markets_known);
        // Traders keep what they know and add what is now on their round.
        for trader in &mut self.traders {
            let round = &self.beats[trader.mode][trader.home];
            let known = std::mem::take(&mut trader.known);
            trader.known = round
                .iter()
                .map(|&t| {
                    let old = known.iter().find(|k| k.0 == t).map(|k| k.1.clone());
                    (t, old.unwrap_or_else(|| self.gossip[trader.home][t].clone()))
                })
                .collect();
        }
    }
}
