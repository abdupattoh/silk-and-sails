//! Merchants with warehouses of their own. They buy what keeps when it is cheap
//! for the place, hold it, and sell when it is dear: grain bought at harvest is
//! what a town eats in late winter. Where their own town runs short they send
//! for a whole cargo from another's warehouse.

use serde::{Deserialize, Serialize};
use crate::books::Holder;
use crate::{Carrier, Shipment, World};

/// What one town's merchants have between them.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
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
                self.to_owners(s, -stake, crate::From::Merchants);
                let town = &mut self.settlements[s];
                town.merchants = Merchants { cash: 0.0, stock: vec![0.0; goods], usual, stake };
                self.hand(Holder::Households(s), Holder::Dealers(s), stake);
            }
            for &g in &ids {
                let price = self.price(s, g);
                let town = &mut self.settlements[s];
                town.merchants.usual[g] += (price - town.merchants.usual[g]) / rules.memory_days;
                let (usual, held, daily) = (town.merchants.usual[g], town.merchants.stock[g], town.daily[g]);
                let (on_sale, aim) = (town.stock[g], town.target[g]);
                // A lot: a few days' use, so that no one day's dealing swings
                // the price.
                let lot = (daily * rules.lot_days).max(town.target[g] * 0.05);
                // What another cargo from abroad would cost here. Goods that always
                // pay to bring are never dear against what they have lately cost.
                let gains = rules.from_abroad && self.cheapest_abroad(s, g, rules.freight).is_some_and(|x| x.0 * rules.sell_above < price);
                if gains && (self.day + s as u64).is_multiple_of(rules.order_days) {
                    self.order_abroad(s, g, daily, daily * rules.cargo_days - held);
                }
                if price < usual * rules.buy_below && (rules.buy_above_target <= 0.0 || on_sale > aim * rules.buy_above_target) {
                    let room = (daily * (rules.hold_days + self.built(s, |w| w.stock_days)) - held).max(0.0);
                    let cash = self.settlements[s].merchants.cash;
                    let cash = if rules.trade_credit > 0.0 { cash.max(0.0) } else { cash };
                    let (got, cost) = self.draw(s, g, lot.min(room), cash, true);
                    let m = &mut self.settlements[s].merchants;
                    m.cash -= cost;
                    m.stock[g] += got;
                } else if gains || price > usual * rules.sell_above {
                    if held > 1e-9 {
                        let coin = if rules.for_coin { self.settlements[s].market_cash.max(0.0) / price.max(1e-9) } else { f64::INFINITY };
                        let amount = lot.min(held).min(self.can_pay_for(s, g)).min(self.room_for(s, g)).min(coin);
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
                    self.hand(Holder::Dealers(s), Holder::Households(s), spare);
                    self.to_owners(s, spare, crate::From::Merchants);
                }
            }
        }
    }

    /// Where abroad a good comes cheapest delivered: that price, the market, the
    /// freight of a unit of bulk, and the days.
    fn cheapest_abroad(&self, to: usize, g: usize, rate: f64) -> Option<(f64, usize, f64, u32)> {
        (0..self.settlements.len())
            .filter(|&s| self.settlements[s].outside.is_some() && self.settlements[s].used[g] && self.for_sale(s, g) > 1e-6)
            .filter_map(|s| {
                let (carry, days) = self.carriage(to, s, rate)?;
                let landed = (self.price(s, g) * self.ask() + carry * self.config.goods[g].bulk) / self.arriving(s, to).max(1e-9);
                Some((landed, s, carry, days))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
    }

    /// Has an agent abroad buy a cargo and send it, for coin in hand or on what
    /// credit the merchants have. What is used while it is at sea, `daily`, is
    /// ordered on top of what is `wanted`, or the quay runs bare before it lands.
    fn order_abroad(&mut self, to: usize, g: usize, daily: f64, wanted: f64) {
        let Some((rate, credit)) = self.config.merchants.as_ref().map(|m| (m.freight, m.trade_credit)) else { return };
        let Some((_, from, carry, days)) = self.cheapest_abroad(to, g, rate) else { return };
        let wanted = (wanted + daily * f64::from(days) - self.coming(to, g)).min(self.for_sale(from, g));
        let m = &self.settlements[to].merchants;
        let (cash, freight) = ((m.cash + credit * m.stake).max(0.0), carry * self.config.goods[g].bulk);
        // So much that the freight can be paid as well.
        let price = self.price(from, g) * self.ask();
        let wanted = wanted.min(cash / (price + freight).max(1e-9));
        if wanted <= 1e-6 {
            return;
        }
        let (got, cost) = self.draw(from, g, wanted, cash - freight * wanted, false);
        if got <= 0.0 {
            return;
        }
        let fee = freight * got;
        self.settlements[to].merchants.cash -= cost + fee;
        let sound = got * (1.0 - self.config.goods[g].spoil * self.keeping(g)).powi(days as i32);
        self.totals.spoiled[g] += got - sound;
        self.send(Shipment { from, to, good: g, amount: sound, arrives: 0, stored: true, days, fee, by: Carrier::Waiting, tithe: false });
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
            let sent = Shipment { from, to, good: g, amount: sound, arrives: 0, stored: true, days, fee: carriage, by: Carrier::Waiting, tithe: false };
            self.send(sent);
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
}

#[cfg(test)]
mod tests {
    use crate::{Config, World};

    #[test]
    fn merchants_order_abroad_for_gain_and_make_no_coin() {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        let mut w = World::new(c);
        // A good that some market abroad sells and a town that ships reach.
        let ways = |w: &World| {
            (0..w.settlements.len())
                .filter(|&s| w.settlements[s].outside.is_none())
                .flat_map(|s| (0..w.config.goods.len()).map(move |g| (s, g)))
                .find(|&(s, g)| w.cheapest_abroad(s, g, 0.05).is_some())
        };
        let (s, g) = ways(&w).unwrap();
        w.settlements[s].household_cash -= 1000.0;
        w.settlements[s].merchants = super::Merchants { cash: 1000.0, stock: vec![0.0; w.config.goods.len()], usual: vec![1.0; w.config.goods.len()], stake: 1000.0 };
        let coin = w.total_money();
        w.order_abroad(s, g, 0.0, 5.0);
        assert!(w.coming(s, g) > 0.0 && w.settlements[s].merchants.cash >= 0.0);
        assert!((w.total_money() - coin).abs() < 1e-6);
        // With no coin left they order on credit, and no further than it goes.
        w.config.merchants.as_mut().unwrap().trade_credit = 2.0;
        let more = w.coming(s, g);
        w.order_abroad(s, g, 0.0, 1e9);
        assert!(w.coming(s, g) > more && w.settlements[s].merchants.cash >= -2000.0 - 1e-6);
        // Nobody lives abroad to spend what the freight cost.
        assert!(w.settlements.iter().filter(|t| t.outside.is_some()).all(|t| t.household_cash == 0.0));
        assert!((w.total_money() - coin).abs() < 1e-6);
    }
}

#[cfg(test)]
mod over_the_sea {
    use crate::{Config, World};

    fn world() -> World {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        c.market.abroad_sells_its_own = true;
        c.market.cargoes_travel = false;
        c.provision.as_mut().unwrap().export.as_mut().unwrap().consigns = true;
        World::new(c)
    }

    #[test]
    fn merchants_send_cargoes_and_are_paid_when_they_land() {
        let mut w = world();
        let wool = w.config.good_index("wool").unwrap();
        let port = (0..w.settlements.len()).find(|&s| w.exports(s)).unwrap();
        let abroad = (0..w.settlements.len()).find(|&o| w.abroad_buys(o, wool)).expect("a market that buys wool");
        let goods = w.config.goods.len();
        // So full a quay that it goes cheap, and the merchants have coin.
        w.settlements[port].stock[wool] = 4000.0;
        w.settlements[abroad].stock[wool] = 0.0;
        w.settlements[port].household_cash -= 5000.0;
        w.settlements[port].merchants = super::Merchants { cash: 5000.0, stock: vec![0.0; goods], usual: vec![1.0; goods], stake: 5000.0 };
        let coin = w.total_money();
        for day in 0..w.config.merchants.as_ref().unwrap().order_days {
            w.day = day;
            w.consign();
        }
        let x = w.shipments.iter().find(|x| x.from == port && x.good == wool).expect("a cargo").clone();
        assert!(w.settlements[x.to].outside.is_some() && w.abroad_buys(x.to, wool));
        let (sent, held) = (w.settlements[port].merchants.cash, w.settlements[abroad].stock[wool]);
        assert!(sent < 5000.0, "the goods and the freight are paid as they leave");
        w.shipments.retain(|y| y.from == port && y.good == wool);
        let fees: f64 = w.shipments.iter().map(|x| x.fee).sum();
        for y in std::mem::take(&mut w.shipments) {
            w.land(&y);
        }
        assert!(w.settlements[port].merchants.cash > sent && w.totals.exported[wool] > 0.0);
        assert!(w.settlements[abroad].stock[wool] >= held);
        // Only the freight, which nobody carried here, is gone with the other cargoes' own.
        assert!(w.total_money() + fees <= coin + 1e-6);
    }

    #[test]
    fn a_market_abroad_never_sells_back_what_it_came_to_buy() {
        let mut w = world();
        let wool = w.config.good_index("wool").unwrap();
        let buyer = (0..w.settlements.len()).find(|&o| w.abroad_buys(o, wool)).unwrap();
        w.settlements[buyer].stock[wool] = 100.0;
        assert_eq!(w.for_sale(buyer, wool), 0.0);
        w.config.market.abroad_sells_its_own = false;
        assert!(w.for_sale(buyer, wool) > 0.0);
    }

    #[test]
    fn markets_abroad_share_their_coin_and_make_none() {
        let mut w = world();
        w.config.market.abroad_settles_together = true;
        let far: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_some()).collect();
        assert!(far.len() > 1);
        w.settlements[far[0]].market_cash = 0.0;
        let coin = w.total_money();
        w.trade_abroad();
        assert!((w.total_money() - coin).abs() < 1e-6);
        let level = |s: usize| w.settlements[s].market_cash / w.settlements[s].market_float;
        assert!(far.iter().all(|&s| (level(s) - level(far[0])).abs() < 1e-9 && level(s) > 0.0));
    }
}
