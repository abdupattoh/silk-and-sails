//! Markets beyond the map. Each is a town nobody lives in, out to sea, that
//! only ships can reach. It makes and uses what its pack says, at its own
//! prices. It keeps its own coin, which may run down to nothing but no
//! further, so the coin in the world still adds up; or it settles with the
//! rest of the world and never runs out.

use crate::map::{Map, Terrain};
use crate::{Group, Report, Settlement, World};

/// Sea tiles on the edge of the map, spread out, for `count` markets.
pub(crate) fn harbours(map: &Map, count: usize) -> Vec<usize> {
    let edge: Vec<usize> = (0..map.width * map.height)
        .filter(|&i| {
            let (x, y) = map.xy(i);
            map.at(i) == Terrain::Sea && (x == 0 || y == 0 || y as usize == map.height - 1)
        })
        .collect();
    if edge.is_empty() {
        return Vec::new();
    }
    // In order down the coast, however the tiles were numbered.
    let mut along = edge;
    along.sort_by_key(|&i| {
        let (x, y) = map.xy(i);
        (y, x)
    });
    (0..count).map(|k| along[(2 * k + 1) * along.len() / (2 * count)]).collect()
}

impl World {
    /// The town that stands for the pack's `k`th outside market.
    pub(crate) fn abroad(&self, k: usize, tile: usize) -> Settlement {
        let c = &self.config;
        let market = &c.outside[k];
        let goods = c.goods.len();
        let listed = |g: usize| market.goods.get(&c.goods[g].name);
        let year = self.year();
        let target: Vec<f64> = (0..goods).map(|g| listed(g).map_or(1.0, |o| (o.a_day(year, 1.0) * c.market.stock_days).max(1.0))).collect();
        let used: Vec<bool> = (0..goods).map(|g| listed(g).is_some_and(|o| o.open_in(year))).collect();
        let none = Group { people: 0.0, purse: 0.0, earns: 0.0, fed: 1.0, hungry: 0.0, takings: 0.0, kept: (0, 0.0) };
        Settlement {
            name: market.name.clone(),
            tile,
            outside: Some(k),
            stock: (0..goods).map(|g| if used[g] { target[g] } else { 0.0 }).collect(),
            held: vec![0.0; goods],
            merchants: Default::default(),
            target,
            daily: vec![0.0; goods],
            made_here: vec![false; goods],
            used,
            market_float: market.credit,
            market_cash: market.credit,
            groups: vec![none; c.services.len() + 1],
            service_wanted: vec![0.0; c.services.len()],
            served: vec![0.0; c.services.len()],
            space: vec![0.0; c.stores.len()],
            added_space: vec![0.0; c.stores.len()],
            dug: vec![0.0; c.recipes.len()],
            works: vec![0.0; c.works.len()],
            stalls: u32::MAX,
            berths: u32::MAX,
            harbour: true,
            ..Settlement::empty()
        }
    }

    /// What a unit fetches at an outside market, against its base price.
    pub(crate) fn abroad_price(&self, k: usize, g: usize) -> f64 {
        self.config.outside[k].goods.get(&self.config.goods[g].name).map_or(1.0, |o| o.price_in(self.year()))
    }

    /// Whether trade with this market is forbidden.
    pub fn is_embargoed(&self, s: usize) -> bool {
        !self.config.policies.embargoed.is_empty()
            && self.settlements[s].outside.is_some_and(|k| self.config.policies.embargoed.contains(&self.config.outside[k].name))
    }

    /// The coin an outside market will still take for its goods. It gathers no
    /// more than so many times what it opened with (twice, usually), so trade with it can run out of
    /// balance only by its credit, either way.
    pub(crate) fn abroad_wants(&self, s: usize) -> f64 {
        if self.is_embargoed(s) {
            return 0.0;
        }
        let town = &self.settlements[s];
        let most = town.outside.map_or(2.0, |k| self.config.outside[k].coin_most);
        (most * town.market_float - town.market_cash).max(0.0)
    }

    /// Whether an outside market is there to buy this good from us.
    pub(crate) fn abroad_buys(&self, s: usize, g: usize) -> bool {
        let offer = self.settlements[s].outside.and_then(|k| self.config.outside[k].goods.get(&self.config.goods[g].name));
        offer.is_some_and(|o| o.price >= 1.0 && o.open_in(self.year()))
    }

    /// Whether an outside market gets this good from us and nobody else.
    pub(crate) fn only_buys(&self, s: usize, g: usize) -> bool {
        self.config.market.abroad_sells_its_own && self.abroad_buys(s, g)
    }

    /// Units a market has to sell: all it holds, unless it is abroad and has
    /// all the coin it will take.
    pub(crate) fn for_sale(&self, s: usize, g: usize) -> f64 {
        let town = &self.settlements[s];
        if town.outside.is_none() {
            return town.stock[g];
        }
        if self.only_buys(s, g) {
            return 0.0;
        }
        town.stock[g].min(self.abroad_wants(s) / (self.price(s, g) * (2.0 - self.bid())).max(1e-9))
    }

    /// Units an outside market will still take: up to three times what it
    /// aims to hold, and no more than its coin pays for.
    pub(crate) fn abroad_room(&self, s: usize, g: usize) -> f64 {
        let town = &self.settlements[s];
        if !town.used[g] || self.is_embargoed(s) {
            return 0.0;
        }
        let price = self.price(s, g) * self.bid();
        let afford = town.market_cash.max(0.0) / price.max(1e-9);
        (town.target[g] * self.config.market.glut_full - town.stock[g]).max(0.0).min(afford)
    }

    /// The wide world makes and uses its goods, a day's worth at most.
    pub(crate) fn trade_abroad(&mut self) {
        // How many times our first people there are now, never under one.
        let grown = (self.settlements.iter().map(|t| f64::from(t.population)).sum::<f64>() / f64::from(self.first_people.max(1))).max(1.0);
        let grown = if self.first_people == 0 { 1.0 } else { grown };
        let review = self.day.is_multiple_of(30);
        let year = self.year();
        if self.config.market.abroad_settles_together {
            self.settle_abroad();
        }
        let mut surplus = 0.0;
        for s in 0..self.settlements.len() {
            let Some(k) = self.settlements[s].outside else { continue };
            let market = &self.config.outside[k];
            let times = if market.scale_with_people { grown } else { 1.0 };
            if review {
                let town = &mut self.settlements[s];
                if market.scale_with_people {
                    // It takes and holds more; no coin is made for it.
                    town.market_float = market.credit * times;
                }
                for (g, good) in self.config.goods.iter().enumerate() {
                    let offer = market.goods.get(&good.name);
                    if let Some(offer) = offer.filter(|o| market.scale_with_people || !o.daily_by_year.is_empty()) {
                        town.target[g] = (offer.a_day(year, times) * self.config.market.stock_days).max(1.0);
                    }
                }
            }
            if market.settles {
                let town = &mut self.settlements[s];
                // Counted with what is struck: the mint strikes so much less, or
                // more, and the coin in the world still adds up.
                surplus += town.market_float - town.market_cash;
                self.totals.minted += town.market_float - town.market_cash;
                town.market_cash = town.market_float;
            }
            for (g, good) in self.config.goods.iter().enumerate() {
                let Some(offer) = self.config.outside[k].goods.get(&good.name) else { continue };
                let town = &mut self.settlements[s];
                town.used[g] = offer.open_in(year);
                if !town.used[g] {
                    // What is left there when a trade ends is used up there.
                    self.totals.used[g] += std::mem::take(&mut town.stock[g]);
                    continue;
                }
                let mut most = offer.a_day(year, times);
                let elastic = self.config.outside[k].elastic_supply;
                if elastic > 0.0 {
                    let (aim, held) = (town.target[g].max(1.0), town.stock[g].max(1.0));
                    let away = (aim / held).max(held / aim);
                    most *= (1.0 + elastic * (away - 1.0)).min(4.0);
                }
                let only_buys = self.config.market.abroad_sells_its_own && offer.price >= 1.0;
                let change = if only_buys { -most.min(town.stock[g]) } else { (town.target[g] - town.stock[g]).clamp(-most, most) };
                town.stock[g] += change;
                if change > 0.0 {
                    self.totals.made[g] += change;
                    self.totals.made_abroad[g] += change;
                } else {
                    self.totals.used[g] -= change;
                }
            }
        }
        if self.config.market.surplus_lent && surplus != 0.0 {
            self.lend_abroad(surplus);
        }
    }

    /// Those who own lend a day's surplus abroad, or have from there what the day
    /// fell short by, each as their purse is of all such purses.
    fn lend_abroad(&mut self, surplus: f64) {
        let owners: Vec<(usize, usize)> = (0..self.settlements.len()).filter(|&s| self.settlements[s].outside.is_none() && self.settlements[s].population > 0).filter_map(|s| Some((s, self.owners(s)?))).collect();
        let has = |w: &World, (s, k): (usize, usize)| w.settlements[s].groups[k].purse.min(w.settlements[s].household_cash).max(0.0);
        let all: f64 = owners.iter().map(|&o| has(self, o)).sum();
        if all <= 0.0 {
            return;
        }
        let part = (surplus / all).min(1.0);
        for (s, k) in owners {
            let sent = has(self, (s, k)) * part;
            let town = &mut self.settlements[s];
            town.groups[k].purse -= sent;
            town.household_cash -= sent;
            self.totals.minted -= sent;
            self.totals.lent_abroad += sent;
        }
    }

    /// Shares the coin of the markets abroad among them by what each opened with.
    fn settle_abroad(&mut self) {
        let own = |w: &World, t: &Settlement| t.outside.is_some_and(|k| !w.config.outside[k].settles);
        let (cash, float) = self.settlements.iter().filter(|t| own(self, t)).fold((0.0, 0.0), |a, t| (a.0 + t.market_cash, a.1 + t.market_float));
        if float > 0.0 {
            for s in 0..self.settlements.len() {
                if own(self, &self.settlements[s]) {
                    self.settlements[s].market_cash = cash * self.settlements[s].market_float / float;
                }
            }
        }
    }

    /// What is asked at an outside market is known in every port and pack.
    pub(crate) fn hear_of_abroad(&mut self) {
        for o in 0..self.settlements.len() {
            if self.settlements[o].outside.is_none() {
                continue;
            }
            let report = Report { prices: self.prices(o).into(), stocks: self.settlements[o].stock.as_slice().into(), day: self.day };
            for row in &mut self.gossip {
                row[o] = report.clone();
            }
            for trader in &mut self.traders {
                if let Some(known) = trader.known.iter_mut().find(|known| known.0 == o) {
                    known.1 = report.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod supply_that_answers {
    use super::*;
    use crate::config::{Config, Outside};

    fn abroad(change: impl Fn(&mut Outside)) -> (World, usize, usize) {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        c.outside.iter_mut().for_each(change);
        let w = World::new(c);
        let s = w.settlements.iter().position(|t| t.name == "Bruges").unwrap();
        let salt = w.config.good_index("salt").unwrap();
        (w, s, salt)
    }

    #[test]
    fn a_market_that_settles_never_runs_out_of_coin() {
        for (settles, left) in [(false, 0.0), (true, 1.0)] {
            let (mut w, s, _) = abroad(|o| o.settles = settles);
            let full = w.settlements[s].market_float;
            w.settlements[s].market_cash = 0.0;
            let (coin, struck) = (w.total_money(), w.totals.minted);
            w.trade_abroad();
            assert_eq!(w.settlements[s].market_cash, left * full);
            assert!((w.total_money() - coin - (w.totals.minted - struck)).abs() < 1e-6);
        }
    }

    #[test]
    fn a_surplus_is_lent_abroad_and_a_shortfall_earned_there() {
        for (spent, lent) in [(900.0, 900.0), (-900.0, -900.0)] {
            let (mut w, s, _) = abroad(|o| o.settles = true);
            w.config.market.surplus_lent = true;
            w.trade_abroad();
            let home = |w: &World| w.settlements.iter().map(|t| t.household_cash).sum::<f64>();
            let (coin, struck, before, out) = (w.total_money(), w.totals.minted, home(&w), w.totals.lent_abroad);
            w.settlements[s].market_cash -= spent;
            w.trade_abroad();
            assert!((home(&w) - before + lent).abs() < 1e-6 && (w.totals.lent_abroad - out - lent).abs() < 1e-6);
            // The mint counts no more and no less than before.
            assert!((w.totals.minted - struck).abs() < 1e-6 && (w.total_money() - coin).abs() < 900.0 + 1e-6);
        }
    }

    #[test]
    fn a_war_cuts_what_is_dealt_in_for_its_years_alone() {
        let layer = "[[outside]]\nname = \"Bruges\"\nwars = [[1740, 1748, 0.5, 0.25]]\n";
        let c = Config::parse_layers(include_str!("../../../packs/northern_1400.toml"), &[layer]).unwrap();
        let goods = &c.outside.iter().find(|o| o.name == "Bruges").unwrap().goods;
        for offer in goods.values() {
            let (peace, left) = (offer.a_day(1739, 1.0), if offer.price >= 1.0 { 0.5 } else { 0.25 });
            assert!((offer.a_day(1740, 1.0) - peace * left).abs() < 1e-9 && (offer.a_day(1748, 1.0) - peace * left).abs() < 1e-9);
            assert_eq!(offer.a_day(1749, 1.0), peace);
        }
    }

    #[test]
    fn a_market_drained_of_salt_makes_more_of_it() {
        let made = |elastic: f64| {
            let (mut w, s, salt) = abroad(|o| o.elastic_supply = elastic);
            let left = w.settlements[s].target[salt] / 2.0;
            w.settlements[s].stock[salt] = left;
            w.trade_abroad();
            w.settlements[s].stock[salt] - left
        };
        assert!((made(1.0) - 2.0 * made(0.0)).abs() < 1e-6);
    }

    #[test]
    fn a_trade_opens_and_ends_with_its_years() {
        let (mut w, s, salt) = abroad(|o| {
            if let Some(offer) = o.goods.get_mut("salt") {
                (offer.from_year, offer.until_year) = (1402, 1404);
            }
        });
        let on_sale = |w: &mut World, year: i64| {
            w.day = (year - 1400) as u64 * w.config.seasons.year_days;
            w.trade_abroad();
            (w.for_sale(s, salt) > 0.0, w.abroad_room(s, salt) > 0.0)
        };
        assert_eq!(on_sale(&mut w, 1401), (false, false));
        assert_eq!(on_sale(&mut w, 1402), (true, true));
        assert_eq!(on_sale(&mut w, 1403), (true, true));
        assert_eq!(on_sale(&mut w, 1404), (false, false));
    }

    /// From one tile off the coast a mule once found its way to every town.
    #[test]
    fn nothing_goes_overland_from_a_market_abroad() {
        let (w, _, _) = abroad(|_| {});
        let map = &w.map;
        let shore = |i: usize| map.at(i) == Terrain::Sea && map.neighbours(i).any(|j| map.at(j) != Terrain::Sea && map.at(j) != Terrain::River);
        let sea = (0..map.width * map.height).find(|&i| shore(i)).unwrap();
        let mut sites: Vec<usize> = w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| t.tile).collect();
        sites.push(sea);
        let last = sites.len() - 1;
        let mut sails = false;
        for t in &w.config.transports {
            let routes = crate::map::Routes::new(map, &sites, t, &w.config.roads, w.config.map.km_per_tile);
            let any = (0..last).any(|s| routes.get(last, s).is_some() || routes.get(s, last).is_some());
            assert!(t.quay || !any, "{}", t.name);
            sails |= any;
        }
        assert!(sails);
    }

    #[test]
    fn a_dated_trade_keeps_to_its_amounts_however_many_we_are() {
        let (mut w, s, salt) = abroad(|o| {
            o.scale_with_people = true;
            if let Some(offer) = o.goods.get_mut("salt") {
                offer.daily_by_year = vec![(1410, 10.0), (1430, 40.0)];
            }
        });
        w.first_people /= 3;
        let days = w.config.market.stock_days;
        for (year, daily) in [(1405, 10.0), (1410, 10.0), (1420, 20.0), (1430, 40.0), (1500, 40.0)] {
            w.day = (year - 1400) as u64 * w.config.seasons.year_days;
            w.day = w.day.next_multiple_of(30);
            w.settlements[s].stock[salt] = 0.0;
            w.trade_abroad();
            assert!((w.settlements[s].stock[salt] - daily).abs() < 1e-6, "{year}");
            assert!((w.settlements[s].target[salt] - daily * days).abs() < 1e-6, "{year}");
        }
    }

    #[test]
    fn a_price_abroad_can_go_by_date() {
        let (mut w, s, salt) = abroad(|o| {
            if let Some(offer) = o.goods.get_mut("salt") {
                offer.price_by_year = vec![(1410, 4.0), (1430, 1.0)];
            }
        });
        let k = w.settlements[s].outside.unwrap();
        for (year, price) in [(1400, 4.0), (1410, 4.0), (1420, 2.0), (1430, 1.0), (1500, 1.0)] {
            w.day = (year - 1400) as u64 * w.config.seasons.year_days;
            assert!((w.abroad_price(k, salt) - price).abs() < 1e-9, "{year}");
        }
    }

    #[test]
    fn a_market_full_of_coin_sells_only_if_it_may_hold_more() {
        for (most, sells) in [(2.0, false), (4.0, true)] {
            let (mut w, s, salt) = abroad(|o| o.coin_most = most);
            w.settlements[s].market_cash = 2.0 * w.settlements[s].market_float;
            assert_eq!(w.for_sale(s, salt) > 0.0, sells);
        }
    }
}
