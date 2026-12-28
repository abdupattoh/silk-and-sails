//! How a large town is fed from far off. Carriers choose one load at a time
//! for what it earns, which crowds grain out, so a town past a certain size
//! orders its food ahead from places with some to spare.

use crate::World;

/// Food ordered and on its way.
#[derive(Clone, Debug)]
pub struct Shipment {
    pub from: usize,
    pub to: usize,
    pub good: usize,
    pub amount: f64,
    pub arrives: u64,
    /// Bound for a merchant's warehouse rather than the market.
    pub stored: bool,
}

impl World {
    /// Coin to carry a unit of bulk between two towns, and the days it takes.
    /// `rate` is the pack's price for a day by road. With `freight_by_vehicle`,
    /// whichever vehicle does the run cheapest sets it, by what its day costs
    /// for each unit it holds against a cart's: so water comes cheaper.
    pub(crate) fn carriage(&self, a: usize, b: usize, rate: f64) -> Option<(f64, u32)> {
        let ways = self.routes.iter().zip(&self.config.transports).filter_map(|(r, t)| r.get(a, b).map(|r| (t, r.days)));
        if !self.config.market.freight_by_vehicle {
            let days = ways.map(|w| w.1).min()?;
            return Some((rate * f64::from(days), days));
        }
        let a_day = |t: &crate::config::Transport| t.cost_per_day / t.capacity;
        let road = self.config.transports.iter().filter(|t| !t.quay && t.needs.is_none()).map(a_day).fold(f64::MAX, f64::min);
        ways.map(|(t, days)| (rate * a_day(t) / road * f64::from(days), days)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
    }

    /// Food of a good on its way to a town.
    pub fn coming(&self, s: usize, g: usize) -> f64 {
        self.shipments.iter().filter(|x| x.to == s && x.good == g).map(|x| x.amount).sum()
    }

    /// Room in a town's store that goods already on the way will not take.
    /// Goods that share a store share its room.
    fn room_unspoken_for(&self, s: usize, g: usize) -> f64 {
        let kind = self.store_of(g);
        let due: f64 = self.shipments.iter().filter(|x| x.to == s && !x.stored && self.store_of(x.good) == kind).map(|x| x.amount * self.config.goods[x.good].bulk).sum();
        (self.room_for(s, g) - due / self.config.goods[g].bulk).max(0.0)
    }

    /// Lets each large town order for the days ahead.
    pub(crate) fn provision(&mut self) {
        let Some(rules) = self.config.provision.clone() else { return };
        for city in 0..self.settlements.len() {
            let town = &self.settlements[city];
            if town.outside.is_some() || town.population < rules.from_people {
                continue;
            }
            for name in &rules.goods {
                let Some(g) = self.config.good_index(name) else { continue };
                let town = &self.settlements[city];
                if !town.used[g] {
                    continue;
                }
                let aim = town.daily[g] * rules.cover_days;
                let have = town.stock[g] + self.coming(city, g);
                let mut wanted = (aim - have).min(self.room_unspoken_for(city, g));
                // A share of the gap each day, so that orders are spread.
                wanted /= rules.order_days;
                if wanted > 0.0 {
                    self.order(city, g, wanted);
                }
            }
        }
    }

    /// Buys up to `wanted` units for a town, where they come cheapest
    /// delivered.
    fn order(&mut self, city: usize, g: usize, mut wanted: f64) {
        let Some(rules) = self.config.provision.clone() else { return };
        let bulk = self.config.goods[g].bulk;
        let price = self.price(city, g);
        // Delivered price and where from.
        let mut offers: Vec<(f64, usize)> = (0..self.settlements.len())
            .filter(|&s| s != city)
            .filter(|&s| self.settlements[s].stock[g] > self.settlements[s].daily[g] * rules.keep_days)
            .filter_map(|s| {
                let (carry, _) = self.carriage(city, s, rules.freight)?;
                let delivered = self.asking(s, g) + carry * bulk;
                (delivered < price).then_some((delivered, s))
            })
            .collect();
        offers.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // The town buys on credit, within reason.
        let credit = if self.config.market.unpaid == crate::config::Unpaid::Credit {
            f64::from(self.settlements[city].population) * self.config.market.market_coin_per_head
        } else {
            0.0
        };
        for (_, from) in offers {
            let Some((carry, days)) = self.carriage(city, from, rules.freight) else { continue };
            let funds = self.settlements[city].market_cash + credit;
            if wanted <= 1e-9 || funds <= 1.0 {
                break;
            }
            let spare = self.settlements[from].stock[g] - self.settlements[from].daily[g] * rules.keep_days;
            let freight = carry * bulk;
            // Room in the budget for the freight as well.
            let budget = funds * self.asking(from, g) / (self.asking(from, g) + freight);
            let (got, cost) = self.draw(from, g, wanted.min(spare), budget, true);
            if got <= 1e-9 {
                continue;
            }
            let carriage = freight * got;
            self.settlements[city].market_cash -= cost + carriage;
            // The carriers are the supplier's people, where it has any.
            let seller = &mut self.settlements[from];
            if seller.population > 0 {
                seller.household_cash += carriage;
            } else {
                seller.market_cash += carriage;
            }
            wanted -= got;
            // Some spoils on the way.
            let sound = got * (1.0 - self.config.goods[g].spoil).powi(days as i32);
            self.totals.spoiled[g] += got - sound;
            self.shipments.push(Shipment { from, to: city, good: g, amount: sound, arrives: self.day + u64::from(days), stored: false });
        }
    }
}
