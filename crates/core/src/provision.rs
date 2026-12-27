//! How a large town is fed from far off. Carriers choose one load at a time
//! for what it earns, which crowds grain out, so a town past a certain size
//! orders its food ahead from places with some to spare.

use crate::{Move, World};

/// Food ordered and on its way.
#[derive(Clone, Debug)]
pub struct Shipment {
    pub from: usize,
    pub to: usize,
    pub good: usize,
    pub amount: f64,
    pub arrives: u64,
}

impl World {
    /// Food of a good on its way to a town.
    pub fn coming(&self, s: usize, g: usize) -> f64 {
        self.shipments.iter().filter(|x| x.to == s && x.good == g).map(|x| x.amount).sum()
    }

    /// Lands what has arrived, then lets each large town order for the days
    /// ahead.
    pub(crate) fn provision(&mut self) {
        let Some(rules) = self.config.provision.clone() else { return };
        let day = self.day;
        for x in std::mem::take(&mut self.shipments) {
            if x.arrives > day {
                self.shipments.push(x);
                continue;
            }
            self.settlements[x.to].stock[x.good] += x.amount;
            self.totals.shipped[x.good] += x.amount;
            self.moves.push(Move::Delivered { town: x.to, from: x.from, good: x.good, amount: x.amount });
        }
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
                let mut wanted = (aim - have).min(self.room_for(city, g) - self.coming(city, g));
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
        // Delivered price, days on the way and where from.
        let mut offers: Vec<(f64, u32, usize)> = (0..self.settlements.len())
            .filter(|&s| s != city)
            .filter(|&s| self.settlements[s].stock[g] > self.settlements[s].daily[g] * rules.keep_days)
            .filter_map(|s| {
                let days = self.routes.iter().filter_map(|r| r.get(city, s).map(|r| r.days)).min()?;
                let delivered = self.asking(s, g) + rules.freight * bulk * f64::from(days);
                (delivered < price).then_some((delivered, days, s))
            })
            .collect();
        offers.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
        // The town buys on credit, within reason.
        let credit = f64::from(self.settlements[city].population) * self.config.market.market_coin_per_head;
        for (_, days, from) in offers {
            let funds = self.settlements[city].market_cash + credit;
            if wanted <= 1e-9 || funds <= 1.0 {
                break;
            }
            let spare = self.settlements[from].stock[g] - self.settlements[from].daily[g] * rules.keep_days;
            let freight = rules.freight * bulk * f64::from(days);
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
            self.shipments.push(Shipment { from, to: city, good: g, amount: sound, arrives: self.day + u64::from(days) });
        }
    }
}
