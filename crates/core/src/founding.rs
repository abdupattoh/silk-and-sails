//! New settlements. Now and then a party with coin enough leaves a town to
//! settle good land by water. They pay for the road, build their own houses and
//! set up their own workshops, so no coin appears or vanishes.

use crate::{opening::only_by, Config, beats, industries, name, reserve, targets, Report, Routes, Settlement, Site, World};

impl World {
    /// Each large enough town may send a party out; hungry ones sooner.
    pub(crate) fn consider_founding(&mut self) {
        let f = self.config.founding.clone();
        for from in 0..self.settlements.len() {
            if self.settlements.iter().filter(|t| t.outside.is_none()).count() >= f.max_towns {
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
        // Ruins come before new ground, as houses and fields are there.
        let mut best: Option<((bool, f64), usize, f64)> = None;
        for tile in 0..self.map.width * self.map.height {
            let appeal = self.map.appeal(tile);
            let at = self.map.xy(tile);
            let far = apart((x0, y0), at);
            if appeal <= 0.0 || far > f.range_tiles {
                continue;
            }
            // A deserted town may be taken up again on its own ground.
            let deserted = |s: &Settlement| s.tile == tile && s.population == 0 && s.outside.is_none();
            // Its old neighbours stood as near as they do now.
            let ruin = self.settlements.iter().any(deserted);
            if !ruin && self.settlements.iter().any(|s| apart(self.map.xy(s.tile), at) < f.spacing_tiles) {
                continue;
            }
            let works = industries(&self.config, &self.open_land(tile, f.party).land, f.party, self.year());
            let food = meals_from(&self.config, &works, f.party);
            let score = appeal / (1.0 + far / f.range_tiles);
            // Cleared fields need no margin for a poor first harvest.
            let margin = if ruin { 1.0 } else { f.food_margin };
            if food >= meals * margin && best.is_none_or(|b| (ruin, score) > b.0) {
                best = Some(((ruin, score), tile, far));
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
        let works = crate::shops::divide(&self.config, industries(&self.config, &self.open_land(tile, party).land, party, self.year()));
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
        self.settle(from);

        let goods = self.config.goods.len();
        let ruin = self.settlements.iter().position(|s| s.tile == tile);
        let id = ruin.unwrap_or(self.settlements.len());
        let comfort = self.settlements[from].comfort;
        let town = Settlement {
            outside: None,
            name: name(&self.config.map.names, id),
            tile,
            population: party,
            founders: 0,
            reference_people: party,
            founded: self.day,
            comfort,
            living: 0.0,
            houses: (movers / p.house_size).ceil(),
            tax_paid: 0.0,
            relief_got: 0.0,
            levies: [0.0; 3],
            treasury: 0.0,
            deaths_by: [0.0; 3],
            born: 0,
            died: 0,
            moved_in: party,
            moved_out: 0,
            arrivals: [0.0; 2],
            birth_due: 0.0,
            death_due: 0.0,
            stock: vec![0.0; goods],
            held: vec![0.0; self.config.goods.len()],
            merchants: Default::default(),
            target: targets(&self.config, party, &works),
            space: self.config.stores.iter().map(|k| k.room(party)).collect(),
            daily: vec![0.0; goods],
            used: vec![true; goods],
            made_here: vec![true; goods],
            taken: Vec::new(),
            offtake: Vec::new(),
            abroad_only: Vec::new(),
            fetches: Vec::new(),
            opening_money: carried,
            market_float: self.config.market.market_coin_per_head * movers,
            // The new market starts on credit.
            market_cash: 0.0,
            household_cash: carried - tools,
            groups: Vec::new(),
            dealt: 0.0,
            service_wanted: Vec::new(),
            served: Vec::new(),
            loads: 0.0,
            upkept: 1.0,
            taste: self.even_taste(),
            at_home: 0.0,
            sites: works
                .iter()
                .zip(&reserves)
                .map(|(&(recipe, capacity), &cash)| Site {
                    recipe,
                    capacity,
                    level: 0.5,
                    cash,
                    made: 0.0,
                    kit: 0.0,
                    natural: capacity,
                    backers: Vec::new(),
                    added: 0.0,
                    gear: Vec::new(),
                    larder: Vec::new(),
                    unsold: 0.0,
                    owed: 0.0,
                    lent: 0.0,
                })
                .collect(),
            // Room for a market and quay that others can come to.
            stalls: crate::room_for_people(&self.config, party).0,
            berths: crate::room_for_people(&self.config, party).1,
            laid_out: crate::room_for_people(&self.config, party),
            dug: vec![0.0; self.config.recipes.len()],
            works: vec![0.0; self.config.works.len()],
            stalls_used: 0,
            berths_used: 0,
            turned_from_stalls: 0,
            turned_from_berths: 0,
            added_stalls: 0,
            added_berths: 0,
            added_space: vec![0.0; self.config.stores.len()],
            invested: 0.0,
            queued: 0,
            harbour: false,
            fed: 1.0,
            supplied: 1.0,
            missed_no_food: 0.0,
            missed_no_money: 0.0,
        };
        let done = if ruin.is_some() {
            self.resettle(id, town);
            "settled again"
        } else {
            self.settlements.push(town);
            "founded"
        };
        let text = format!("{} {done} from {}", self.settlements[id].name, self.settlements[from].name);
        self.tell(text);
        // Its land first, as stocks and hands are planned by it.
        self.share_land();
        self.retarget(id);
        self.staff(id);
        if ruin.is_none() {
            self.join_network();
        } else {
            self.open_stations();
        }
    }

    /// New people move into a deserted town. What was built and stored there is
    /// still standing, and its history is kept.
    fn resettle(&mut self, id: usize, new: Settlement) {
        let old = std::mem::replace(&mut self.settlements[id], new);
        let town = &mut self.settlements[id];
        town.name = old.name;
        town.harbour = old.harbour;
        town.houses = town.houses.max(old.houses);
        town.works = old.works;
        // Its quays and halls still stand, and its mines are as far dug as they were.
        for (work, _) in self.config.works.iter().zip(&town.works).filter(|(_, &done)| done >= 1.0) {
            town.stalls += work.stalls;
            town.berths += work.berths;
        }
        town.dug = old.dug;
        let room = 1.0 + self.built(id, |w| w.room);
        let town = &mut self.settlements[id];
        town.space.iter_mut().for_each(|x| *x *= room);
        town.stock = old.stock;
        town.merchants = old.merchants;
        town.treasury += old.treasury;
        town.household_cash += old.household_cash;
        town.market_cash += old.market_cash;
        (town.founders, town.born, town.died, town.deaths_by) = (old.founders, old.born, old.died, old.deaths_by);
        (town.moved_in, town.moved_out) = (old.moved_in + town.moved_in, old.moved_out);
    }

    /// Finds all ways between places as the land and its roads now lie. Gives
    /// how many places there are, and which lie abroad.
    pub(crate) fn find_ways(&mut self) -> (usize, Vec<usize>) {
        let sites: Vec<usize> = self.settlements.iter().map(|s| s.tile).collect();
        let towns = sites.len();
        let km = self.config.map.km_per_tile;
        let away: Vec<u32> = self.settlements.iter().map(|t| t.outside.map_or(0, |k| self.config.outside[k].days_away)).collect();
        self.routes = self
            .config
            .transports
            .iter()
            .map(|t| Routes::new(&self.map, &sites, t, &self.config.roads, km).farther(&away))
            .collect();
        let abroad: Vec<usize> = (0..towns).filter(|&s| self.settlements[s].outside.is_some()).collect();
        only_by(&mut self.routes, self.legal.as_deref(), &abroad, towns);
        (towns, abroad)
    }

    /// Routes, news and traders' rounds take in the newest town.
    fn join_network(&mut self) {
        let (towns, abroad) = self.find_ways();
        for (m, _) in self.config.transports.iter().enumerate().filter(|(_, t)| t.quay) {
            for (s, town) in self.settlements.iter_mut().enumerate() {
                town.harbour |= (0..towns).any(|to| self.routes[m].get(s, to).is_some());
            }
        }
        let unheard = Report {
            prices: self.config.goods.iter().map(|g| g.base_price).collect::<Vec<_>>().into(),
            stocks: Vec::new().into(),
            day: 0,
        };
        for row in &mut self.gossip {
            row.push(unheard.clone());
        }
        self.gossip.push(vec![unheard; towns]);
        self.beats = beats(&self.routes, towns, self.config.traders.markets_known, &abroad);
        // A trader whose round the new town falls on takes it up, in place of
        // the last town of this land on it.
        let new = towns - 1;
        for trader in &mut self.traders {
            if self.beats[trader.mode][trader.home].contains(&new) && trader.known.len() > 1 {
                let news = self.gossip[trader.home][new].clone();
                if trader.known.len() < self.config.traders.markets_known {
                    trader.known.push((new, news));
                } else if let Some(last) = trader.known.iter_mut().rfind(|k| self.settlements[k.0].outside.is_none()) {
                    *last = (new, news);
                }
            }
        }
        self.open_stations();
    }
}

/// Meals a day that a new town could make from its own land. Raw food counts,
/// and so does food that a workshop can make when every input comes from that
/// land. Each land product is counted once, at its best use.
fn meals_from(config: &Config, works: &[(usize, f64)], people: u32) -> f64 {
    let index = |name: &str| config.good_index(name);
    // What the land gives, per good.
    let mut grown = vec![0.0; config.goods.len()];
    for &(r, capacity) in works {
        let recipe = &config.recipes[r];
        if !recipe.land.is_empty() {
            if let Some(g) = index(&recipe.output) {
                grown[g] += capacity;
            }
        }
    }
    let mut meals = 0.0;
    for (g, good) in config.goods.iter().enumerate().filter(|&(g, _)| grown[g] > 0.0) {
        let mut best = grown[g] * good.food;
        for recipe in config.recipes.iter().filter(|r| r.land.is_empty()) {
            let Some(food) = index(&recipe.output).map(|o| config.goods[o].food) else { continue };
            // Made mainly from this, with all the rest to be had here.
            let Some(&need) = recipe.inputs.get(&good.name) else { continue };
            let main = recipe.inputs.values().all(|&n| n <= need);
            if food <= 0.0 || !main || !recipe.inputs.keys().all(|i| index(i).is_some_and(|i| grown[i] > 0.0)) {
                continue;
            }
            let mut units = recipe.per_head * f64::from(people);
            for (input, &n) in &recipe.inputs {
                units = units.min(grown[index(input).unwrap_or(g)] / n);
            }
            best = best.max(units * food);
        }
        meals += best;
    }
    meals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bread_does_not_count_without_the_coal_to_bake_it() {
        let mut c = Config::parse(include_str!("../../../packs/steam_1850.toml")).unwrap();
        // With no porridge to fall back on, only bread is a meal.
        c.goods.iter_mut().for_each(|g| if g.name == "grain" { g.food = 0.0 });
        let recipe = |name: &str| c.recipes.iter().position(|r| r.name == name).unwrap();
        let farm = (recipe("grain farm"), 100.0);
        assert_eq!(meals_from(&c, &[farm], 100), 0.0);
        assert!(meals_from(&c, &[farm, (recipe("colliery"), 100.0)], 100) > 50.0);
    }
}
