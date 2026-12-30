//! Merchants with warehouses of their own. They buy what keeps when it is cheap
//! for the place, hold it, and sell when it is dear: grain bought at harvest is
//! what a town eats in late winter. Where their own town runs short they send
//! for a whole cargo from another's warehouse.

use crate::{Move, Shipment, World};

/// What one town's merchants have between them.
#[derive(Clone, Debug, Default)]
pub struct Merchants {
    pub cash: f64,
    /// Units of each good in their warehouses.
    pub stock: Vec<f64>,
    /// What each good has lately cost here, over `memory_days`.
    pub usual: Vec<f64>,
    /// Coin the townspeople put up.
    pub stake: f64,
}

impl World {
    /// A day of the merchants' buying, selling and sending for goods.
    pub(crate) fn merchants(&mut self) {
        let Some(rules) = self.config.merchants.clone() else { return };
        let goods = self.config.goods.len();
        let ids: Vec<usize> = rules.goods.iter().filter_map(|n| self.config.good_index(n)).collect();
        for s in 0..self.settlements.len() {
            if self.settlements[s].outside.is_some() {
                continue;
            }
            self.spoil_warehouse(s);
            let town = &self.settlements[s];
            if town.merchants.stock.is_empty() {
                if town.population < rules.from_people {
                    continue;
                }
                // The first of them are staked by the town's households.
                let stake = (rules.stake_per_head * f64::from(town.population)).min(town.household_cash * 0.5).max(0.0);
                let usual: Vec<f64> = (0..goods).map(|g| self.price(s, g)).collect();
                self.to_owners(s, -stake);
                let town = &mut self.settlements[s];
                town.household_cash -= stake;
                town.merchants = Merchants { cash: stake, stock: vec![0.0; goods], usual, stake };
            }
            for &g in &ids {
                let price = self.price(s, g);
                let town = &mut self.settlements[s];
                town.merchants.usual[g] += (price - town.merchants.usual[g]) / rules.memory_days;
                let (usual, held, daily) = (town.merchants.usual[g], town.merchants.stock[g], town.daily[g]);
                // A lot: a few days' use, so that no one day's dealing swings
                // the price.
                let lot = (daily * rules.lot_days).max(town.target[g] * 0.05);
                if price < usual * rules.buy_below && (rules.buy_above_target <= 0.0 || town.stock[g] > town.target[g] * rules.buy_above_target) {
                    let room = (daily * (rules.hold_days + self.built(s, |w| w.stock_days)) - held).max(0.0);
                    let cash = self.settlements[s].merchants.cash;
                    let (got, cost) = self.draw(s, g, lot.min(room), cash, true);
                    let m = &mut self.settlements[s].merchants;
                    m.cash -= cost;
                    m.stock[g] += got;
                } else if price > usual * rules.sell_above {
                    if held > 1e-9 {
                        let amount = lot.min(held).min(self.can_pay_for(s, g)).min(self.room_for(s, g));
                        let paid = self.give(s, g, amount);
                        let m = &mut self.settlements[s].merchants;
                        m.cash += paid;
                        m.stock[g] -= amount;
                    } else if (self.day + s as u64).is_multiple_of(rules.order_days) {
                        self.send_for(s, g, daily * rules.cargo_days);
                    }
                }
            }
            // Profits beyond what trade needs go home.
            if self.day.is_multiple_of(rules.payout_days.max(1)) {
                let m = &self.settlements[s].merchants;
                let spare = (m.cash - 1.25 * m.stake).max(0.0) * 0.5;
                if spare > 0.0 {
                    let town = &mut self.settlements[s];
                    town.merchants.cash -= spare;
                    town.household_cash += spare;
                    self.to_owners(s, spare);
                }
            }
        }
    }

    /// Orders up to `wanted` units from other towns' warehouses, where they come
    /// cheapest delivered and well under what they fetch here.
    fn send_for(&mut self, to: usize, g: usize, mut wanted: f64) {
        let Some(rules) = self.config.merchants.clone() else { return };
        let bulk = self.config.goods[g].bulk;
        let price = self.price(to, g);
        wanted -= self.coming(to, g);
        let mut offers: Vec<(f64, usize)> = (0..self.settlements.len())
            .filter(|&s| s != to && self.settlements[s].merchants.stock.get(g).is_some_and(|&x| x > 1e-6))
            .filter_map(|s| {
                let (carry, _) = self.carriage(to, s, rules.freight)?;
                let delivered = (self.price(s, g) + carry * bulk) / self.arriving(s, to).max(1e-9);
                (delivered * rules.sell_above < price).then_some((delivered, s))
            })
            .collect();
        offers.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (_, from) in offers {
            let Some((carry, days)) = self.carriage(to, from, rules.freight) else { continue };
            if wanted <= 1e-6 {
                break;
            }
            let (asked, freight) = (self.price(from, g), carry * bulk);
            let amount = wanted.min(self.settlements[from].merchants.stock[g]).min(self.settlements[to].merchants.cash / (asked + freight).max(1e-9));
            if amount <= 1e-6 {
                continue;
            }
            let (goods, carriage) = (asked * amount, freight * amount);
            self.settlements[to].merchants.cash -= goods + carriage;
            self.settlements[from].merchants.cash += goods;
            self.settlements[from].merchants.stock[g] -= amount;
            let sound = amount * (1.0 - self.config.goods[g].spoil * self.keeping(g)).powi(days as i32);
            self.totals.spoiled[g] += amount - sound;
            let sent = Shipment { from, to, good: g, amount: sound, arrives: self.day + u64::from(days), stored: true };
            // The carriers are the supplier's people.
            self.send(sent);
            self.settlements[from].household_cash += carriage;
            wanted -= amount;
        }
    }

    fn spoil_warehouse(&mut self, s: usize) {
        for g in 0..self.settlements[s].merchants.stock.len() {
            let held = self.settlements[s].merchants.stock[g];
            if held > 0.0 && self.config.goods[g].spoil > 0.0 {
                let lost = held * (self.config.goods[g].spoil * self.keeping(g)).min(1.0);
                self.settlements[s].merchants.stock[g] -= lost;
                self.totals.spoiled[g] += lost;
            }
        }
    }

    /// Lands every cargo that has arrived, in the market or in the warehouse of
    /// those who sent for it.
    pub(crate) fn land_cargoes(&mut self) {
        let day = self.day;
        for x in std::mem::take(&mut self.shipments) {
            if x.arrives > day {
                self.shipments.push(x);
                continue;
            }
            if self.settlements[x.from].outside.is_some() {
                self.totals.ordered_abroad[x.good] += x.amount;
            }
            if self.cargo_lost(&x) {
                continue;
            }
            match self.settlements[x.to].merchants.stock.get_mut(x.good).filter(|_| x.stored) {
                Some(held) => *held += x.amount,
                None => self.settlements[x.to].stock[x.good] += x.amount,
            }
            self.totals.shipped[x.good] += x.amount;
            self.moves.push(Move::Delivered { town: x.to, from: x.from, good: x.good, amount: x.amount });
        }
    }
}
