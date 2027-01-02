//! How a large town is fed from far off. Carriers choose one load at a time
//! for what it earns, which crowds grain out, so a town past a certain size
//! orders its food ahead from places with some to spare.

use serde::{Deserialize, Serialize};
use crate::{Move, World};

/// Food ordered and on its way.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Shipment {
    pub from: usize,
    pub to: usize,
    pub good: usize,
    pub amount: f64,
    pub arrives: u64,
    /// Bound for a merchant's warehouse rather than the market.
    pub stored: bool,
    /// Days the supplier's people would take over the way.
    pub days: u32,
    /// Coin the buyer has put by for whoever carries it, until it is paid.
    pub fee: f64,
    pub by: Carrier,
    /// Tithe sheaves: sold where they land, for the people of the seat.
    pub tithe: bool,
}

/// Who has a shipment in hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Carrier {
    /// The supplier's own people: it lands on the day it `arrives`.
    Suppliers,
    /// Nobody yet: it waits for a trader until the day it `arrives`.
    Waiting,
    /// This trader, who lands it when they get there.
    Trader(usize),
}

impl World {
    /// Coin to carry a unit of bulk between two towns, and the days it takes.
    /// `rate` is the pack's price for a day by road. With `freight_by_vehicle`,
    /// whichever vehicle of its time does the run cheapest sets it, by what its day costs
    /// for each unit it holds against a cart's: so water comes cheaper.
    pub(crate) fn carriage(&self, a: usize, b: usize, rate: f64) -> Option<(f64, u32)> {
        let year = self.year();
        let ways = self.routes.iter().zip(&self.config.transports).filter(|x| x.1.from_year <= year).filter_map(|(r, t)| r.get(a, b).map(|r| (t, r.days, self.span(r))));
        if !self.config.market.freight_by_vehicle {
            let (days, span) = ways.map(|w| (w.1, w.2)).min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))?;
            return Some((rate * span, days));
        }
        let a_day = |t: &crate::config::Transport| t.cost_per_day / t.capacity;
        let road = self.config.transports.iter().filter(|t| !t.quay && t.needs.is_none()).map(a_day).fold(f64::MAX, f64::min);
        ways.map(|(t, days, span)| (rate * a_day(t) / road * span, days)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
    }

    /// The transport that carries an order between two towns: the cheapest over
    /// the whole way for what it holds, as `carriage` prices it.
    pub fn carrier(&self, a: usize, b: usize) -> Option<usize> {
        let a_day = |m: usize| self.config.transports[m].cost_per_day / self.config.transports[m].capacity;
        let whole = |m: usize| self.routes[m].get(a, b).map(|r| (m, a_day(m) * self.span(r), r.days));
        let year = self.year();
        (0..self.routes.len()).filter(|&m| self.config.transports[m].from_year <= year).filter_map(whole).min_by(|x, y| x.1.total_cmp(&y.1).then(x.2.cmp(&y.2))).map(|x| x.0)
    }

    /// How many vehicles of the kind that carries it a cargo fills.
    pub(crate) fn loads(&self, x: &Shipment) -> f64 {
        self.carrier(x.from, x.to).map_or(0.0, |m| x.amount * self.config.goods[x.good].bulk / self.config.transports[m].capacity)
    }

    /// Puts up a cargo for the traders to carry, or sends it on its way.
    pub(crate) fn send(&mut self, mut x: Shipment) {
        if self.config.market.freight_waits > 0 {
            x.by = Carrier::Waiting;
            x.arrives = self.day + self.config.market.freight_waits;
        } else {
            self.send_by_suppliers(&mut x);
        }
        self.shipments.push(x);
    }

    /// Carts a farm's tithe of the day to the lord's seat, if it keeps and there
    /// is a way. Tenants owed the carting. Returns the units that leave.
    pub(crate) fn cart_tithe(&mut self, s: usize, w: usize, g: usize, units: f64) -> f64 {
        let Some((seat, share)) = self.tithe_in_kind(s, w) else { return 0.0 };
        let Some((_, days)) = self.carriage(seat, s, 0.0) else { return 0.0 };
        let sheaves = units * share;
        if sheaves <= 0.0 {
            return 0.0;
        }
        let sound = sheaves * (1.0 - self.config.goods[g].spoil).powi(days as i32);
        self.totals.spoiled[g] += sheaves - sound;
        let mut x = Shipment { from: s, to: seat, good: g, amount: sound, arrives: 0, stored: false, days, fee: 0.0, by: Carrier::Suppliers, tithe: true };
        self.send_by_suppliers(&mut x);
        self.shipments.push(x);
        sheaves
    }

    fn send_by_suppliers(&mut self, x: &mut Shipment) {
        x.by = Carrier::Suppliers;
        x.arrives = self.day + u64::from(x.days);
        // Goods from over the sea are fetched by the city's own shippers.
        // Nobody lives at a market abroad, so coin paid there would be out of use for good.
        let from = &self.settlements[x.from];
        let paid = if from.outside.is_none() && (from.population > 0 || x.stored) { x.from } else { x.to };
        // What a foreign ship earns is paid to its own people.
        if let Some((port, k)) = [x.from, x.to].into_iter().find_map(|s| Some((s, self.settlements[s].outside?))) {
            let theirs = x.fee * crate::config::by_line(&self.config.outside[k].foreign_ships, self.year()).unwrap_or(0.0);
            self.settlements[port].market_cash += theirs;
            x.fee -= theirs;
        }
        self.settlements[paid].household_cash += std::mem::take(&mut x.fee);
        if self.config.market.cargoes_travel {
            let loads = self.loads(x);
            if let Some(mode) = self.carrier(x.from, x.to) {
                self.wear(mode, x.from, x.to, loads);
            }
        }
    }

    /// Lands every cargo that the suppliers' people have brought, and sends
    /// those on that no trader came for.
    pub(crate) fn land_cargoes(&mut self) {
        let day = self.day;
        for mut x in std::mem::take(&mut self.shipments) {
            match x.by {
                Carrier::Suppliers if x.arrives <= day => {
                    if !self.cargo_lost(&x) {
                        self.land(&x);
                    }
                }
                Carrier::Waiting if x.arrives <= day => {
                    self.send_by_suppliers(&mut x);
                    self.shipments.push(x);
                }
                _ => self.shipments.push(x),
            }
        }
    }

    /// Puts a cargo in the market, or in the warehouse of those who sent for it.
    pub(crate) fn land(&mut self, x: &Shipment) {
        if self.settlements[x.to].outside.is_some() {
            // Sold over the sea for the port that sent it.
            let paid = self.give(x.to, x.good, x.amount);
            self.settlements[x.from].merchants.cash += paid;
            self.totals.exported[x.good] += x.amount;
            self.moves.push(Move::Delivered { town: x.to, from: x.from, good: x.good, amount: x.amount });
            return;
        }
        match self.settlements[x.to].merchants.stock.get_mut(x.good).filter(|_| x.stored) {
            Some(held) => *held += x.amount,
            None if x.tithe => {
                let paid = self.give(x.to, x.good, x.amount);
                self.settlements[x.to].household_cash += paid;
            }
            None => self.settlements[x.to].stock[x.good] += x.amount,
        }
        self.totals.shipped[x.good] += x.amount;
        if self.settlements[x.from].outside.is_some() {
            self.totals.ordered_abroad[x.good] += x.amount;
        }
        self.moves.push(Move::Delivered { town: x.to, from: x.from, good: x.good, amount: x.amount });
    }

    /// Counts a cargo as taken by robbers or the sea. Freight is paid on
    /// delivery, so the buyer keeps that coin.
    pub(crate) fn lose(&mut self, x: &Shipment) {
        self.totals.lost[x.good] += x.amount;
        if self.settlements[x.from].outside.is_some() {
            self.totals.ordered_abroad[x.good] += x.amount;
        }
        let abroad = self.settlements[x.to].outside.is_some();
        let buyer = &mut self.settlements[if abroad { x.from } else { x.to }];
        if x.stored || abroad {
            buyer.merchants.cash += x.fee;
        } else {
            buyer.market_cash += x.fee;
        }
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

    /// Units of a good each harbour gathers for the ships.
    pub(crate) fn export_cargo(&self, g: usize) -> f64 {
        let Some(rules) = self.config.provision.as_ref().and_then(|p| p.export.as_ref()) else { return 0.0 };
        let name = &self.config.goods[g].name;
        let daily: f64 = self.config.outside.iter().filter_map(|m| m.goods.get(name)).filter(|o| o.price >= 1.0 && o.open_in(self.year())).map(|o| o.a_day(self.year(), 1.0)).sum();
        daily * rules.cargo_days / self.harbours().max(1) as f64
    }

    pub(crate) fn quay_prices(&self) -> bool {
        self.config.provision.as_ref().and_then(|p| p.export.as_ref()).is_some_and(|e| e.quay_prices)
    }

    /// Whether a town's merchants gather cargoes: a port of some size.
    pub(crate) fn exports(&self, s: usize) -> bool {
        let town = &self.settlements[s];
        let least = self.config.merchants.as_ref().map_or(0, |m| m.from_people);
        town.outside.is_none() && town.harbour && town.population >= least.max(1) && self.sails_abroad(s)
    }

    /// How much of a good may be taken from `from` to sell at `to`. Over the
    /// sea only goes what a town holds beyond its reserve.
    pub(crate) fn to_spare(&self, from: usize, to: usize, g: usize) -> f64 {
        let town = &self.settlements[from];
        let reserve = self.config.provision.as_ref().and_then(|p| p.export.as_ref());
        match reserve {
            Some(rules) if town.outside.is_none() && self.settlements[to].outside.is_some() => (town.stock[g] - town.daily[g] * rules.keeps(&self.config.goods[g])).max(0.0),
            _ => f64::INFINITY,
        }
    }

    /// Whether some ship of these years can sail from here to a market over the sea.
    fn sails_abroad(&self, s: usize) -> bool {
        let year = self.year();
        let abroad = |o: usize| self.config.transports.iter().enumerate().any(|(m, t)| t.quay && t.from_year <= year && self.routes[m].get(s, o).is_some());
        (0..self.settlements.len()).any(|o| self.settlements[o].outside.is_some() && abroad(o))
    }

    fn harbours(&self) -> usize {
        (0..self.settlements.len()).filter(|&s| self.exports(s)).count()
    }

    /// What a unit made in a town is worth there to the merchant who ships it,
    /// against its base price: the best paid over the sea, less his share and
    /// the carriage to the port he would use.
    pub(crate) fn fetches_abroad(&self, s: usize, g: usize) -> f64 {
        let Some(rules) = &self.config.provision else { return 0.0 };
        // A town just founded has no ways yet.
        if s >= self.gossip.len() || self.export_cargo(g) <= 0.0 {
            return 0.0;
        }
        let margin = self.config.merchants.as_ref().map_or(1.15, |m| m.sell_above);
        let paid = self.best_abroad(g) / margin / (2.0 - self.bid());
        let bulk = self.config.goods[g].bulk;
        let at_port = |p: usize| if p == s { Some(0.0) } else { self.carriage(p, s, rules.freight).map(|c| c.0 * bulk) };
        let carriage = (0..self.settlements.len()).filter(|&p| self.exports(p)).filter_map(at_port).fold(f64::INFINITY, f64::min);
        ((paid - carriage) / self.config.goods[g].base_price).max(0.0)
    }

    /// The best a good fetches over the sea now, where there is room for more.
    fn best_abroad(&self, g: usize) -> f64 {
        (0..self.settlements.len()).filter(|&s| self.settlements[s].outside.is_some() && self.abroad_room(s, g) > 0.0).map(|s| self.price(s, g) * self.bid()).fold(0.0, f64::max)
    }

    /// Port merchants buy inland what will fetch more over the sea, from towns
    /// with more than their reserve.
    fn gather_cargoes(&mut self) {
        let Some(rules) = self.config.provision.clone() else { return };
        let Some(export) = rules.export else { return };
        let margin = self.config.merchants.as_ref().map_or(1.15, |m| m.sell_above);
        for g in 0..self.config.goods.len() {
            let cargo = self.export_cargo(g);
            if cargo <= 0.0 {
                continue;
            }
            let keep_days = export.keeps(&self.config.goods[g]);
            // The best that is paid for it over the sea.
            let fetches = self.best_abroad(g);
            for port in 0..self.settlements.len() {
                if !self.exports(port) {
                    continue;
                }
                let have = self.settlements[port].stock[g] + self.coming(port, g);
                let wanted = (cargo - have).min(self.room_unspoken_for(port, g)) / rules.order_days;
                if wanted > 0.0 {
                    self.order(port, g, wanted, fetches / margin, keep_days, true);
                }
            }
        }
    }

    /// Merchants of the ports buy what lies on the quay and send it to where it
    /// brings most over the sea, when that pays for it, its freight and their
    /// share. They go by the coin and the credit they have, and are paid when
    /// it lands.
    pub(crate) fn consign(&mut self) {
        let Some(rules) = self.config.provision.clone().filter(|p| p.export.as_ref().is_some_and(|e| e.consigns)) else { return };
        let Some((margin, every, credit)) = self.config.merchants.as_ref().map(|m| (m.sell_above, m.order_days, m.trade_credit)) else { return };
        let goods: Vec<usize> = (0..self.config.goods.len()).filter(|&g| self.export_cargo(g) > 0.0).collect();
        let ports: Vec<usize> = (0..self.settlements.len()).filter(|&s| (self.day + s as u64).is_multiple_of(every) && self.exports(s)).collect();
        let abroad: Vec<usize> = (0..self.settlements.len()).filter(|&o| self.settlements[o].outside.is_some()).collect();
        for s in ports {
            for &g in &goods {
                let bulk = self.config.goods[g].bulk;
                // Only where it was sold, not where it came from.
                let abroad: Vec<usize> = abroad.iter().copied().filter(|&o| self.abroad_buys(o, g)).collect();
                // What a unit brings there with so much more of it landed.
                let brings = |to: usize, units: f64| {
                    let (carry, days) = self.carriage(to, s, rules.freight)?;
                    let mut there = self.report(to);
                    let mut stocks = there.stocks.to_vec();
                    stocks[g] += self.coming(to, g);
                    there.stocks = stocks.into();
                    let glut = self.glut(to, g, &there, units);
                    let spot = self.price(to, g) * self.scarcity_at(to, g, there.stocks[g]) / self.scarcity(to, g).max(1e-9);
                    Some((spot * glut * self.bid() * self.arriving(s, to) - carry * bulk, to, carry * bulk, days))
                };
                let Some(most) = abroad.iter().map(|&o| self.to_spare(s, o, g)).reduce(f64::min) else { continue };
                let most = most.min(self.settlements[s].stock[g]);
                let asking = self.asking(s, g);
                let purse = { let m = &self.settlements[s].merchants; m.cash + credit * m.stake };
                // No more than the market will take at a good price.
                let room = |o: usize| {
                    let all = self.abroad_room(o, g);
                    let all = if self.only_buys(o, g) { all.min(self.settlements[o].target[g] - self.settlements[o].stock[g]) } else { all };
                    all - self.coming(o, g)
                };
                let most = most.min(abroad.iter().map(|&o| room(o)).fold(0.0, f64::max));
                // All of it, or as much as still pays.
                let sent = [1.0, 0.5, 0.25].into_iter().find_map(|part| {
                    let units = most * part;
                    let best = abroad.iter().filter(|&&o| room(o) >= units).filter_map(|&o| brings(o, units)).max_by(|a, b| a.0.total_cmp(&b.0))?;
                    (units > 1e-3 && best.0 >= asking * margin).then_some((units, best))
                });
                let Some((units, (_, to, freight, days))) = sent else { continue };
                let units = units.min(purse / (asking + freight).max(1e-9));
                if units <= 1e-3 {
                    continue;
                }
                let (units, cost) = self.draw(s, g, units, purse - freight * units, true);
                let fee = freight * units;
                self.settlements[s].merchants.cash -= cost + fee;
                let sound = units * (1.0 - self.config.goods[g].spoil).powi(days as i32);
                self.totals.spoiled[g] += units - sound;
                self.send(Shipment { from: s, to, good: g, amount: sound, arrives: 0, stored: false, days, fee, by: Carrier::Waiting, tithe: false });
            }
        }
    }

    /// Lets each large town order for the days ahead.
    pub(crate) fn provision(&mut self) {
        let Some(rules) = self.config.provision.clone() else { return };
        self.gather_cargoes();
        self.consign();
        for city in 0..self.settlements.len() {
            let town = &self.settlements[city];
            let short = rules.deficit_below > 0.0 && town.population > 0 && self.own_food_share(city) < rules.deficit_below;
            if town.outside.is_some() || (town.population < rules.from_people && !short) {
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
                    self.order(city, g, wanted, self.price(city, g), rules.keep_days, false);
                }
            }
        }
    }

    /// Buys up to `wanted` units for a town, where they come cheapest
    /// delivered and under `limit` a unit, from towns holding more than
    /// `keep_days` of their own use.
    fn order(&mut self, city: usize, g: usize, mut wanted: f64, limit: f64, keep_days: f64, for_export: bool) {
        let Some(rules) = self.config.provision.clone() else { return };
        let bulk = self.config.goods[g].bulk;
        // Delivered price and where from.
        let mut offers: Vec<(f64, usize)> = (0..self.settlements.len())
            .filter(|&s| s != city)
            // Nothing is brought from over the sea to be sent back.
            .filter(|&s| !(for_export && self.settlements[s].outside.is_some()))
            .filter(|&s| self.settlements[s].stock[g] > self.settlements[s].daily[g] * keep_days)
            .filter_map(|s| {
                // Too dear where it lies, before anything is paid to bring it.
                let asking = self.asking(s, g);
                if asking >= limit {
                    return None;
                }
                let (carry, _) = self.carriage(city, s, rules.freight)?;
                let delivered = (asking + carry * bulk) / self.arriving(s, city).max(1e-9);
                (delivered < limit).then_some((delivered, s))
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
            let spare = self.for_sale(from, g) - self.settlements[from].daily[g] * keep_days;
            let freight = carry * bulk;
            // Room in the budget for the freight as well.
            let budget = funds * self.asking(from, g) / (self.asking(from, g) + freight);
            let (got, cost) = self.draw(from, g, wanted.min(spare), budget, true);
            if got <= 1e-9 {
                continue;
            }
            let carriage = freight * got;
            self.settlements[city].market_cash -= cost + carriage;
            wanted -= got;
            // Some spoils on the way.
            let sound = got * (1.0 - self.config.goods[g].spoil).powi(days as i32);
            self.totals.spoiled[g] += got - sound;
            let sent = Shipment { from, to: city, good: g, amount: sound, arrives: 0, stored: false, days, fee: carriage, by: Carrier::Waiting, tithe: false };
            self.send(sent);
        }
    }
}

#[cfg(test)]
mod kept_back {
    use crate::{Config, World};

    #[test]
    fn freight_in_foreign_ships_goes_to_their_own_people() {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        c.outside.iter_mut().for_each(|o| o.foreign_ships = vec![(1400, 0.7), (1500, 0.3)]);
        let mut w = World::new(c);
        let abroad = w.settlements.iter().position(|t| t.outside.is_some()).unwrap();
        for (from, to, theirs) in [(abroad, 0, 70.0), (0, abroad, 70.0), (0, 1, 0.0)] {
            let before = (w.settlements[abroad].market_cash, w.settlements.iter().map(|t| t.household_cash).sum::<f64>());
            w.send(crate::provision::Shipment { from, to, good: 0, amount: 1.0, arrives: 0, stored: false, days: 2, fee: 100.0, by: crate::provision::Carrier::Waiting, tithe: false });
            let home: f64 = w.settlements.iter().map(|t| t.household_cash).sum();
            assert!((w.settlements[abroad].market_cash - before.0 - theirs).abs() < 1e-6 && (home - before.1 - 100.0 + theirs).abs() < 1e-6);
        }
    }

    #[test]
    fn a_reserve_for_food_lets_wool_go_over_the_sea() {
        let spare = |food_only: bool| {
            let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
            c.labour.settle_days = 0;
            c.provision.as_mut().unwrap().export.as_mut().unwrap().reserve_food_only = food_only;
            let mut w = World::new(c);
            let abroad = w.settlements.iter().position(|t| t.outside.is_some()).unwrap();
            let [wool, grain] = ["wool", "grain"].map(|n| w.config.good_index(n).unwrap());
            for g in [wool, grain] {
                // Ten days of what the town uses.
                w.settlements[0].daily[g] = 2.0;
                w.settlements[0].stock[g] = 20.0;
            }
            (w.to_spare(0, abroad, wool), w.to_spare(0, abroad, grain))
        };
        assert_eq!(spare(false), (0.0, 0.0));
        assert_eq!(spare(true), (20.0, 0.0));
    }
}

#[cfg(test)]
mod carrying {
    use crate::{Config, World};

    fn world(change: impl Fn(&mut Config)) -> World {
        let mut c = Config::parse(include_str!("../../../packs/steam_1850.toml")).unwrap();
        c.labour.settle_days = 0;
        change(&mut c);
        World::new(c)
    }

    #[test]
    fn orders_wait_for_a_vehicle_to_be_invented() {
        let run = |from_year: i64| {
            let w = world(|c| c.transports.iter_mut().filter(|t| t.name == "steamer").for_each(|t| t.from_year = from_year));
            let steamer = w.config.transports.iter().position(|t| t.name == "steamer").unwrap();
            let towns = w.settlements.len();
            let pairs: Vec<(usize, usize)> = (0..towns).flat_map(|a| (0..towns).map(move |b| (a, b))).filter(|&(a, b)| a != b).collect();
            let cost: f64 = pairs.iter().filter_map(|&(a, b)| w.carriage(a, b, 1.0)).map(|c| c.0).sum();
            (pairs.iter().filter(|&&(a, b)| w.carrier(a, b) == Some(steamer)).count(), cost)
        };
        let (known, unknown) = (run(1800), run(1900));
        assert!(known.0 > 0 && unknown.0 == 0 && unknown.1 > known.1, "{known:?} {unknown:?}");
    }

    /// The pack has no other ship for the sea.
    #[test]
    fn no_town_is_a_sea_port_before_its_ships_are_invented() {
        let ports = |from_year: i64| {
            let w = world(|c| c.transports.iter_mut().filter(|t| t.name == "steamer").for_each(|t| t.from_year = from_year));
            (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none() && w.sails_abroad(s)).count()
        };
        let (known, unknown) = (ports(1800), ports(1900));
        assert!(known > 0 && unknown == 0, "{known} {unknown}");
    }

    #[test]
    fn orders_go_by_the_vehicle_they_are_priced_by() {
        // Trains dear by the day, but quick.
        let mut w = world(|c| c.transports.iter_mut().filter(|t| t.name == "train").for_each(|t| t.cost_per_day = 225.0));
        for routes in &mut w.routes {
            routes.open.fill(true);
        }
        let train = w.config.transports.iter().position(|t| t.name == "train").unwrap();
        let towns = w.settlements.len();
        let mut by_train = 0;
        for (a, b) in (0..towns).flat_map(|a| (0..towns).map(move |b| (a, b))).filter(|(a, b)| a != b) {
            let Some(m) = w.carrier(a, b) else { continue };
            by_train += usize::from(m == train);
            let cost = |m: usize| w.routes[m].get(a, b).map(|r| w.config.transports[m].cost_per_day / w.config.transports[m].capacity * w.span(r));
            assert!((0..w.routes.len()).filter_map(cost).all(|x| x >= cost(m).unwrap() - 1e-12));
        }
        assert!(by_train > 0, "no order goes by train");
    }

    #[test]
    fn a_station_loads_trains_faster_and_nothing_else() {
        let mut w = world(|c| {
            c.works.iter_mut().filter(|x| x.name == "station").for_each(|x| x.handling = 12.5);
            c.market.stall_bulk_per_day = 40.0;
            c.market.count_laytime = true;
        });
        let mode = |w: &World, name: &str| w.config.transports.iter().position(|t| t.name == name).unwrap();
        let (train, wagon) = (mode(&w, "train"), mode(&w, "wagon"));
        let station = w.config.works.iter().position(|x| x.name == "station").unwrap();
        w.settlements[0].works[station] = 0.0;
        assert_eq!(w.handled_in_a_day(train, 0), 40.0);
        w.settlements[0].works[station] = 1.0;
        w.settlements[1].works[station] = 1.0;
        assert_eq!(w.handled_in_a_day(train, 0), 500.0);
        assert_eq!(w.handled_in_a_day(wagon, 0), 40.0);
        // Three days in, leaving on the third, and three out.
        assert_eq!(w.laytime(train, 0, 1, 1200.0), 5.0);
        w.config.market.count_laytime = false;
        assert_eq!(w.laytime(train, 0, 1, 1200.0), 0.0);
    }
}

#[cfg(test)]
mod travelling {
    use super::{Carrier, Shipment};
    use crate::{Config, World};

    fn world(travel: bool, chance: f64) -> World {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        c.market.cargoes_travel = travel;
        (c.bandits.chance_per_day, c.bandits.sea_chance) = (chance, chance);
        World::new(c)
    }

    /// Two towns joined by a way of more than a day, and a cargo between them.
    fn cargo(w: &World) -> Shipment {
        let n = w.settlements.iter().filter(|t| t.outside.is_none()).count();
        let pairs = (0..n).flat_map(|a| (0..n).map(move |b| (a, b)));
        let by_road = |&(a, b): &(usize, usize)| a != b && w.carrier(a, b).is_some_and(|m| !w.config.transports[m].quay);
        let (from, to) = pairs.into_iter().find(by_road).expect("two towns joined by road");
        Shipment { from, to, good: 0, amount: 10.0, arrives: w.day, stored: false, days: 2, fee: 0.0, by: Carrier::Suppliers, tithe: false }
    }

    #[test]
    fn a_cargo_is_robbed_only_where_it_travels() {
        for (travel, chance, landed) in [(false, 1.0, true), (true, 0.0, true), (true, 1.0, false)] {
            let mut w = world(travel, chance);
            w.config.bandits.road_safety = 0.0;
            let x = cargo(&w);
            let (to, before, all) = (x.to, w.settlements[x.to].stock[0], w.goods_in_world(0));
            w.shipments = vec![x];
            w.land_cargoes();
            assert_eq!(w.settlements[to].stock[0] > before, landed, "travels {travel}, chance {chance}");
            assert_eq!(w.totals.lost[0], if landed { 0.0 } else { 10.0 });
            assert!((w.goods_in_world(0) + w.totals.lost[0] - all - 10.0).abs() < 1e-6);
        }
    }

    #[test]
    fn a_cargo_wears_the_road_by_its_size() {
        for travel in [false, true] {
            let mut w = world(travel, 0.0);
            let x = cargo(&w);
            let before: f64 = w.map.traffic.iter().sum();
            let (from, to, loads) = (x.from, x.to, w.loads(&x));
            let tiles = w.routes[w.carrier(from, to).unwrap()].get(from, to).unwrap().path.len() as f64;
            w.send(x);
            let worn = w.map.traffic.iter().sum::<f64>() - before;
            assert!((worn - if travel { loads * tiles } else { 0.0 }).abs() < 1e-6);
        }
    }
}
