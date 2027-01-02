//! Traders and their vehicles: what they load, where they go, what they sell,
//! and how many of them there are.

use crate::books::Holder;
use super::*;

/// In a list of what a trader might load: freight for others.
const FREIGHT: usize = usize::MAX;

impl World {
    pub(crate) fn act(&mut self, i: usize) {
        if self.traders[i].retired {
            return;
        }
        match self.traders[i].place {
            Place::Road { from, to, left } => {
                let mut due = self.upkeep(i);
                if self.config.market.sub_day_routes {
                    if let Some(route) = self.routes[self.traders[i].mode].get(from, to) {
                        due *= route.span / f64::from(route.days.max(1));
                    }
                }
                self.pay(i, to, due);
                self.waylay(i);
                if left > 1 {
                    self.traders[i].place = Place::Road { from, to, left: left - 1 };
                } else {
                    self.arrive(i, to);
                }
            }
            Place::At(here) if self.traders[i].handling > 0.0 => {
                self.pay(i, here, self.resting(self.traders[i].mode));
                self.work_cargo(i, here);
                if self.traders[i].handling <= 0.0 {
                    if let Some(to) = self.traders[i].bound.take() {
                        self.set_out(i, here, to);
                    }
                }
            }
            Place::At(here) => {
                // Traders live off their savings too, and spend them locally.
                let own = &self.config.transports[self.traders[i].mode];
                let per_load = self.config.traders.capital_per_load;
                let comfortable = (2.0 * self.config.traders.starting_cash).max(own.capacity * per_load * 1.5);
                let keeps = self.config.traders.ships_keep_a_load && own.quay;
                let comfortable = if keeps { comfortable.max(self.traders[i].full_hold) } else { comfortable };
                let treat = (self.traders[i].cash - comfortable).max(0.0) * 0.25;
                // Abroad there is nobody to treat, to stake a newcomer, or to
                // change vehicles with.
                let abroad = self.settlements[here].outside.is_some();
                if !abroad {
                    let spent = self.pay(i, here, treat);
                    self.traders[i].spent += spent;
                    self.to_owners(here, spent, crate::From::Carriers);
                    self.restake(i, here);
                }
                let freight = self.traders[i].freight.is_some();
                if freight || self.traders[i].cargo.is_some() {
                    // Still waiting to unload.
                    self.pay(i, here, self.resting(self.traders[i].mode));
                }
                if freight && !self.unload_freight(i, here) {
                    return;
                }
                if self.traders[i].cargo.is_some() {
                    if !self.sell(i, here, freight) {
                        self.move_on(i, here);
                        return;
                    }
                }
                if !abroad && self.rng.unit() < RETHINK {
                    self.rethink(i, here);
                }
                self.decide(i, here);
            }
        }
    }

    /// Moves coins from a trader to a town's households, never below zero.
    pub(crate) fn pay(&mut self, i: usize, town: usize, amount: f64) -> f64 {
        let paid = amount.min(self.traders[i].cash).max(0.0);
        // What a voyage costs abroad is spent by the crew's own households, so
        // that only trade in goods moves a market's coin.
        let home = self.traders[i].home;
        let town = if self.settlements[town].outside.is_some() { home } else { town };
        self.hand(Holder::Carrier(i), Holder::Households(town), paid);
        paid
    }

    /// A trader too poor to travel may be succeeded by a newcomer, staked by
    /// the town's households.
    fn restake(&mut self, i: usize, here: usize) {
        let start = self.config.traders.starting_cash;
        let cash = self.traders[i].cash;
        if cash >= start * 0.2 || self.traders[i].carries().is_some() || self.rng.unit() >= NEWCOMER {
            return;
        }
        let stake = start - cash;
        // Where there are owners, they stake the newcomer from their own purse.
        let can = match self.owners(here) {
            Some(k) => self.settlements[here].groups[k].purse >= stake * 2.0 && self.settlements[here].household_cash >= stake,
            None => self.settlements[here].household_cash > stake * 10.0,
        };
        if can {
            if let Some(k) = self.owners(here) {
                self.settlements[here].groups[k].purse -= stake;
            }
            self.settlements[here].household_cash -= stake;
            self.traders[i].cash = start;
            self.traders[i].home = here;
            // The newcomer starts small.
            self.traders[i].mode = 0;
            let t = &mut self.traders[i];
            (t.mark, t.marked, t.spent, t.full_hold) = (start + self.config.transports[0].price, self.day, 0.0, 0.0);
            self.traders[i].known = self.beats[0][here]
                .iter()
                .map(|&t| (t, self.gossip[here][t].clone()))
                .collect();
        }
    }

    /// Carriers now in the trade.
    pub fn carriers(&self) -> usize {
        self.traders.iter().filter(|t| !t.retired).count()
    }

    /// Coin a carrier of this kind sets out with.
    fn stake_of(&self, mode: usize) -> f64 {
        let t = &self.config.traders;
        t.starting_cash.max(self.config.transports[mode].capacity * t.capital_per_load)
    }

    /// Coin, load at what it cost, and vehicle.
    pub(crate) fn worth(&self, i: usize) -> f64 {
        let t = &self.traders[i];
        t.cash + t.lots().map(|(_, amount, paid)| amount * paid).sum::<f64>() + self.config.transports[t.mode].price
    }

    /// Coin a day that keeps a carrier at home here.
    pub(crate) fn living(&self, s: usize, meals: f64) -> f64 {
        let food = (0..self.config.goods.len())
            .filter(|&g| self.config.goods[g].food > 0.0)
            .map(|g| self.price(s, g) / self.config.goods[g].food)
            .fold(f64::INFINITY, f64::min);
        if food.is_finite() { food * meals } else { 0.0 }
    }

    /// Carriers that have not made a living give up, and owners set up new ones
    /// where those there are have been doing well.
    pub(crate) fn fleet(&mut self) {
        let Some(grow) = self.config.traders.grow.clone() else { return };
        if self.day % grow.review_days.max(1) != 0 {
            return;
        }
        let towns = self.settlements.len();
        // Those of each town, and what they have lately made a day: all together, or
        // each kind by itself.
        let kinds = if grow.each_kind { self.config.transports.len() } else { 1 };
        let lot = |t: &Trader| t.home * kinds + if grow.each_kind { t.mode } else { 0 };
        let mut based = vec![(0usize, 0.0, 0.0); towns * kinds];
        for (i, t) in self.traders.iter().enumerate().filter(|t| !t.1.retired) {
            based[lot(t)].0 += 1;
            let days = self.day.saturating_sub(t.marked);
            if days >= grow.judged_days / 2 {
                based[lot(t)].1 += (self.worth(i) - t.mark + t.spent) / days as f64;
                based[lot(t)].2 += 1.0;
            }
        }
        let living: Vec<f64> = (0..towns).map(|s| self.living(s, grow.living_meals)).collect();
        for i in 0..self.traders.len() {
            let t = &self.traders[i];
            let Place::At(here) = t.place else { continue };
            let days = self.day.saturating_sub(t.marked);
            if t.retired || days < grow.judged_days {
                continue;
            }
            let made = (self.worth(i) - t.mark + t.spent) / days as f64;
            let poor = made < living[t.home] && t.carries().is_none() && t.handling <= 0.0;
            if poor && self.settlements[here].outside.is_none() {
                based[lot(t)].0 -= 1;
                self.retire(i, here);
            } else {
                let worth = self.worth(i);
                let t = &mut self.traders[i];
                (t.mark, t.marked, t.spent) = (worth, self.day, 0.0);
            }
        }
        for (s, kind) in (0..towns).flat_map(|s| (0..kinds).map(move |k| (s, k))) {
            let town = &self.settlements[s];
            if town.outside.is_some() || town.population == 0 {
                continue;
            }
            let Some(k) = self.owners(s) else { continue };
            let (count, made, judged) = based[s * kinds + kind];
            // What those of the town, or of this kind there, have made a day, over what keeps them.
            // A town with none has nothing to judge by but the news, and tries
            // one.
            let spare = if count == 0 { f64::INFINITY } else if judged > 0.0 { made / judged - living[s] } else { 0.0 };
            if spare <= 0.0 {
                continue;
            }
            // The vehicle that would repay soonest what it and its load cost.
            let mut best: Option<(f64, usize)> = None;
            let prices = self.prices(s);
            let modes = if grow.each_kind { kind..kind + 1 } else { 0..self.config.transports.len() };
            for mode in modes {
                let own = &self.config.transports[mode];
                if own.from_year > self.year() || self.beats[mode][s].is_empty() {
                    continue;
                }
                let cost = own.price + self.stake_of(mode);
                let news = self.beats[mode][s].iter().map(|&t| (t, &self.gossip[s][t]));
                let day = self.options(s, &prices, mode, self.stake_of(mode), news).iter().map(|o| o.0).fold(0.0, f64::max);
                if day * grow.payback_days > cost && spare * grow.payback_days > cost && best.is_none_or(|b| day / cost > b.0) {
                    best = Some((day / cost, mode));
                }
            }
            let Some((_, mode)) = best else { continue };
            let (price, stake) = (self.config.transports[mode].price, self.stake_of(mode));
            let town = &mut self.settlements[s];
            let owners = &mut town.groups[k];
            if owners.purse - self.config.investment.as_ref().map_or(0.0, |p| p.reserve_per_head) * owners.people < price + stake || town.household_cash < price + stake {
                continue;
            }
            // The stake leaves with the carrier; the price of the vehicle is
            // earned by those in town who build it.
            owners.purse -= price + stake;
            town.household_cash -= stake;
            self.set_up(s, mode, stake);
        }
    }

    /// A new carrier of this town, with this coin in hand.
    pub(crate) fn set_up(&mut self, s: usize, mode: usize, cash: f64) {
        let known = self.beats[mode][s].iter().map(|&t| (t, self.gossip[s][t].clone())).collect();
        let new = Trader { home: s, mode, place: Place::At(s), cash, cargo: None, paid: 0.0, extra: Vec::new(), freight: None, handling: 0.0, bound: None, busy: self.day, known, retired: false, mark: cash + self.config.transports[mode].price, marked: self.day, spent: 0.0, full_hold: 0.0 };
        match self.traders.iter().position(|t| t.retired) {
            Some(i) => self.traders[i] = new,
            None => self.traders.push(new),
        }
    }

    /// Gives up the trade, taking the coin home to where they stand.
    pub(crate) fn retire(&mut self, i: usize, here: usize) {
        self.traders[i].retired = true;
        let coin = self.traders[i].cash;
        self.hand(Holder::Carrier(i), Holder::Households(here), coin);
        self.to_owners(here, coin, crate::From::Vehicles);
    }

    pub(crate) fn upkeep(&self, i: usize) -> f64 {
        self.config.transports[self.traders[i].mode].cost_per_day
    }

    /// Takes a place at the market or quay for today, if one is free.
    fn claim(&mut self, i: usize, here: usize) -> bool {
        let quay = self.config.transports[self.traders[i].mode].quay;
        let town = &mut self.settlements[here];
        let (used, room) = if quay {
            (&mut town.berths_used, town.berths)
        } else {
            (&mut town.stalls_used, town.stalls)
        };
        if *used < room {
            *used += 1;
            true
        } else {
            town.queued += 1;
            self.moves.push(Move::Queued { town: here, trader: i });
            if quay {
                town.turned_from_berths += 1;
            } else {
                town.turned_from_stalls += 1;
            }
            false
        }
    }

    /// Sells an old vehicle and buys a better one, if the trade on offer
    /// here justifies it. Money moves to and from the town.
    fn rethink(&mut self, i: usize, here: usize) {
        let prices = self.learn(i, here).prices;
        let current = self.traders[i].mode;
        let resale = (self.config.transports[current].price * RESALE)
            .min(self.settlements[here].household_cash);
        let cash = self.traders[i].cash + resale;
        let top = |o: Vec<(f64, usize, usize, f64)>| o.iter().map(|o| o.0).fold(0.0, f64::max);
        let known = self.traders[i].known.iter().map(|k| (k.0, &k.1));
        let now = top(self.options(here, &prices, current, self.traders[i].cash, known)).max(top(self.freight_offers(here, current)));
        // A quiet day is no reason to sell up; a long quiet spell is.
        if now <= 0.0 && self.day - self.traders[i].busy < PATIENCE {
            return;
        }
        let mut best: Option<(f64, usize)> = None;
        for mode in (0..self.config.transports.len()).filter(|&m| m != current && self.config.transports[m].from_year <= self.year()) {
            let price = self.config.transports[mode].price;
            if price > cash {
                continue;
            }
            let news = self.beats[mode][here].iter().map(|&t| (t, &self.gossip[here][t]));
            let other = top(self.options(here, &prices, mode, cash - price, news)).max(top(self.freight_offers(here, mode)));
            if other > now * SWITCH_GAIN && other > best.map_or(0.0, |b| b.0) {
                best = Some((other, mode));
            }
        }
        if let Some((_, mode)) = best {
            let price = self.config.transports[mode].price;
            self.traders[i].cash = cash - price;
            self.traders[i].mode = mode;
            self.traders[i].home = here;
            self.traders[i].busy = self.day;
            self.traders[i].known = self.beats[mode][here]
                .iter()
                .map(|&t| (t, self.gossip[here][t].clone()))
                .collect();
            self.learn(i, here);
            self.settlements[here].household_cash += price - resale;
            self.to_owners(here, price - resale, crate::From::Vehicles);
        }
    }

    fn arrive(&mut self, i: usize, here: usize) {
        self.traders[i].place = Place::At(here);
        self.moves.push(Move::Arrived { town: here, trader: i });
        // Share what you have seen, where it is newer than the town's news.
        for (town, report) in &self.traders[i].known {
            if report.day > self.gossip[here][*town].day {
                self.gossip[here][*town] = report.clone();
            }
        }
        let freight = self.traders[i].freight.is_some();
        if freight && !self.unload_freight(i, here) {
            return;
        }
        if freight || self.traders[i].cargo.is_some() {
            if self.traders[i].cargo.is_some() {
                self.sell(i, here, freight);
            }
            // The day of arrival is a day's work.
            self.work_cargo(i, here);
        }
    }

    /// Bulk that can be loaded or unloaded in a day for one of this vehicle's
    /// kind here, or nothing if it takes no time.
    pub(crate) fn handled_in_a_day(&self, mode: usize, here: usize) -> f64 {
        let m = &self.config.market;
        let transport = &self.config.transports[mode];
        let town = &self.settlements[here];
        if !transport.quay {
            // Trains load at their station, not at a market stall.
            let own = |x: &(&config::Work, &f64)| *x.1 >= 1.0 && transport.needs.as_ref() == Some(&x.0.name);
            let speed = if transport.needs.is_none() { 1.0 } else { self.config.works.iter().zip(&town.works).find(own).map_or(1.0, |x| x.0.handling.max(1.0)) };
            return m.stall_bulk_per_day * speed;
        }
        let speed = self
            .config
            .works
            .iter()
            .zip(&town.works)
            .filter(|(_, done)| **done >= 1.0)
            .map(|(work, _)| work.handling)
            .fold(1.0, f64::max);
        m.berth_bulk_per_day * speed
    }

    /// The days a vehicle stands while so much is loaded at one town and
    /// unloaded at another, where traders reckon with that.
    pub(crate) fn laytime(&self, mode: usize, from: usize, to: usize, bulk: f64) -> f64 {
        self.lay_days(mode, from, to)(bulk)
    }

    /// The same for loads of any bulk.
    fn lay_days(&self, mode: usize, from: usize, to: usize) -> impl Fn(f64) -> f64 {
        let counted = self.config.market.count_laytime;
        let (out, into) = if counted { (self.handled_in_a_day(mode, from), self.handled_in_a_day(mode, to)) } else { (0.0, 0.0) };
        move |bulk| {
            if !counted {
                return 0.0;
            }
            let days = |day: f64| if day > 0.0 { (bulk / day).ceil() } else { 0.0 };
            // It leaves on the day the last is in.
            (days(out) - 1.0).max(0.0) + days(into)
        }
    }

    /// What a day at rest costs.
    fn resting(&self, mode: usize) -> f64 {
        let t = &self.config.transports[mode];
        t.cost_per_day * t.at_rest
    }

    fn work_cargo(&mut self, i: usize, here: usize) {
        let day = self.handled_in_a_day(self.traders[i].mode, here);
        let left = &mut self.traders[i].handling;
        *left = if day > 0.0 { (*left - day).max(0.0) } else { 0.0 };
    }

    /// Leaves for another town, telling whoever watches.
    fn set_out(&mut self, i: usize, from: usize, to: usize) {
        self.depart(i, from, to);
        if matches!(self.traders[i].place, Place::Road { .. }) {
            self.moves.push(Move::Departed { town: from, trader: i });
        }
    }

    /// Unloads and sells, if there is room. Returns false if the trader must
    /// wait. `claimed` says that they have a stall or berth for the day already.
    fn sell(&mut self, i: usize, here: usize, mut claimed: bool) -> bool {
        if self.traders[i].extra.is_empty() {
            return self.sell_lot(i, here, &mut claimed);
        }
        let lots: Vec<_> = self.traders[i].lots().collect();
        self.traders[i].extra.clear();
        let mut kept = Vec::new();
        for (g, amount, paid) in lots {
            (self.traders[i].cargo, self.traders[i].paid) = (Some((g, amount)), paid);
            self.sell_lot(i, here, &mut claimed);
            kept.extend(self.traders[i].cargo.map(|(g, amount)| (g, amount, paid)));
        }
        let t = &mut self.traders[i];
        let mut kept = kept.into_iter();
        t.cargo = None;
        if let Some((g, amount, paid)) = kept.next() {
            (t.cargo, t.paid) = (Some((g, amount)), paid);
        }
        t.extra = kept.collect();
        t.cargo.is_none()
    }

    /// Sells what the market will take of one good, taking a stall or berth if
    /// the trader has none yet.
    fn sell_lot(&mut self, i: usize, here: usize, claimed: &mut bool) -> bool {
        let Some((g, amount)) = self.traders[i].cargo else { return true };
        // The market takes what it has room for; the rest stays in the pack.
        let taken = amount.min(self.room_for(here, g));
        let taken = taken.min(self.worth_selling(i, here, g, taken));
        let pays_for = self.can_pay_for(here, g);
        let taken = taken.min(pays_for);
        // One with nothing to unload takes up no stall or berth.
        if taken <= 0.0 && amount > 1e-6 {
            return false;
        }
        if !*claimed && !self.claim(i, here) {
            return false;
        }
        *claimed = true;
        let left = amount - taken;
        self.traders[i].cargo = (left > 1e-6).then_some((g, left));
        // A crumb too small to carry on goes in too.
        let taken = if left > 1e-6 || pays_for < amount { taken } else { amount };
        if taken <= 0.0 {
            return false;
        }
        let earned = self.give(here, g, taken);
        self.traders[i].cash += earned;
        if self.settlements[here].outside.is_some() {
            self.totals.exported[g] += taken;
        }
        // No duty of ours is raised abroad.
        let rate = if self.settlements[here].outside.is_some() { 0.0 } else { self.config.tax.duty };
        let duty = self.pay(i, here, earned * rate);
        // Paid to the townsfolk by `pay`, then taken into the town's purse.
        self.hand(Holder::Households(here), Holder::Chest(here), duty);
        if self.settlements[here].outside.is_none() {
            let toll = self.pay(i, here, self.config.market.toll / 2.0 * taken);
            self.pay_porters(here, toll);
        }
        self.settlements[here].loads += taken * self.config.goods[g].bulk;
        if self.handled_in_a_day(self.traders[i].mode, here) > 0.0 {
            self.traders[i].handling += taken * self.config.goods[g].bulk;
        }
        self.totals.shipped[g] += taken;
        if taken > 0.0 {
            self.moves.push(Move::Unloaded { town: here, trader: i, good: g, amount: taken });
        }
        self.traders[i].cargo.is_none()
    }

    /// How many units a market has the coin to buy. Unlimited on credit.
    pub(crate) fn can_pay_for(&self, s: usize, g: usize) -> f64 {
        let town = &self.settlements[s];
        if self.config.market.unpaid == Unpaid::Credit || town.outside.is_some() {
            return f64::INFINITY;
        }
        town.market_cash.max(0.0) / (self.price(s, g) * self.bid()).max(1e-9)
    }

    /// How much of a load can be sold here before the price falls below the
    /// least its trader will take.
    fn worth_selling(&self, i: usize, here: usize, g: usize, load: f64) -> f64 {
        let trader = &self.traders[i];
        let floor = self.config.traders.sell_floor * trader.paid;
        if floor <= 0.0 || self.day.saturating_sub(trader.busy) >= self.config.traders.patience_days {
            return load;
        }
        let stock = self.settlements[here].stock[g];
        let fetches = |more: f64| self.price_at(here, g, stock + more) * self.bid() * self.solvency(here);
        if fetches(load) >= floor {
            return load;
        }
        let (mut low, mut high) = (0.0, load);
        for _ in 0..12 {
            let middle = (low + high) / 2.0;
            if fetches(middle) >= floor {
                low = middle;
            } else {
                high = middle;
            }
        }
        low
    }

    /// A trader who cannot unload takes the load on to the best other market
    /// they know of.
    fn move_on(&mut self, i: usize, here: usize) {
        let Some((g, _)) = self.traders[i].cargo else { return };
        if self.rng.unit() >= EAGERNESS {
            return;
        }
        self.learn(i, here);
        let mode = self.traders[i].mode;
        let best = self.traders[i]
            .known
            .iter()
            .filter(|k| k.0 != here && self.routes[mode].get(here, k.0).is_some())
            .max_by(|a, b| {
                let extra = &self.traders[i].extra;
                if extra.is_empty() {
                    return a.1.prices[g].total_cmp(&b.1.prices[g]);
                }
                let fetches = |r: &Report| self.traders[i].lots().map(|(g, n, _)| n * r.prices[g]).sum::<f64>();
                fetches(&a.1).total_cmp(&fetches(&b.1))
            })
            .map(|k| k.0);
        if let Some(to) = best {
            self.set_out(i, here, to);
        }
    }

    pub(crate) fn prices(&self, town: usize) -> Vec<f64> {
        let level = self.money_level(town);
        (0..self.config.goods.len()).map(|g| self.price_where(town, g, self.settlements[town].stock[g], level)).collect()
    }

    /// A market as it stands.
    pub(crate) fn report(&self, town: usize) -> Report {
        Report { prices: self.prices(town).into(), stocks: self.settlements[town].stock.as_slice().into(), day: self.day }
    }

    /// Updates what a trader knows from where they stand, and returns how the
    /// market there stands.
    fn learn(&mut self, i: usize, here: usize) -> Report {
        let now = self.report(here);
        for k in 0..self.traders[i].known.len() {
            let town = self.traders[i].known[k].0;
            let fresh = if town == here {
                now.clone()
            } else if self.config.market.instant_news {
                self.report(town)
            } else if self.gossip[here][town].day > self.traders[i].known[k].1.day {
                self.gossip[here][town].clone()
            } else {
                continue;
            };
            self.traders[i].known[k].1 = fresh;
        }
        now
    }

    fn depart(&mut self, i: usize, from: usize, to: usize) {
        let mode = self.traders[i].mode;
        if let Some(route) = self.routes[mode].get(from, to) {
            self.traders[i].place = Place::Road { from, to, left: route.days };
            self.wear(mode, from, to, 1.0);
        }
    }

    /// So many vehicles pass along a way. Boats and trains wear no road.
    pub(crate) fn wear(&mut self, mode: usize, from: usize, to: usize, vehicles: f64) {
        let transport = &self.config.transports[mode];
        if transport.quay || transport.needs.is_some() {
            return;
        }
        let Some(route) = self.routes[mode].get(from, to) else { return };
        for &tile in &route.path {
            self.map.traffic[tile] += vehicles;
        }
    }

    /// For each destination and good: what would a full load earn per day,
    /// allowing for what spoils on the way and for the load's own effect on
    /// the price? Returns (profit per day, town, good, worth per unit).
    fn options<'a>(
        &'a self,
        here: usize,
        // The going prices here.
        prices: &[f64],
        mode: usize,
        cash: f64,
        news: impl Iterator<Item = (usize, &'a Report)>,
    ) -> Vec<(f64, usize, usize, f64)> {
        let transport = &self.config.transports[mode];
        let toll = self.config.market.toll;
        let mut options = Vec::new();
        // The same whichever way the trader goes.
        let asking: Vec<(f64, f64)> = (0..self.config.goods.len()).map(|g| (self.asking_at(here, g, prices[g]), self.for_sale(here, g))).collect();
        for (to, there) in news {
            let Some((days, span)) = self.routes[mode].get(here, to).map(|r| (r.days, self.span(r))) else { continue };
            // Nor is the way worth a look if nothing is dearer there.
            let dearer = |g: usize| there.prices[g] * self.bid() * CAUTION - toll > asking[g].0;
            if !(0..asking.len()).any(dearer) {
                continue;
            }
            // The chance of arriving with the load.
            let safe = self.safe_over(self.peril(mode, here, to), days, span);
            let trip_cost = span * transport.cost_per_day;
            let level = self.money_level(to);
            let lay_for = self.lay_days(mode, here, to);
            for (g, good) in self.config.goods.iter().enumerate() {
                let (price, for_sale) = asking[g];
                let fetched = there.prices[g] * self.bid() * CAUTION;
                // Little spoils on the way at best, so a spread that does not
                // pay even so is not worth a closer look.
                if (fetched - toll) * safe <= price {
                    continue;
                }
                let affordable = (cash - trip_cost).max(0.0) / price;
                let units = (transport.capacity / good.bulk)
                    .min(affordable)
                    .min(for_sale)
                    .min(self.to_spare(here, to, g));
                let survive = (1.0 - good.spoil).powi(days as i32);
                // Not worth working out if even the price as heard is too low.
                if (fetched - toll) * survive * safe <= price {
                    continue;
                }
                let lay = lay_for(units * good.bulk);
                let gain = |worth: f64| (worth - price) * units - trip_cost - lay * self.resting(mode);
                // Nor if the load would not pay for the trip at that price.
                if gain((fetched - toll) * survive * safe) <= 0.0 {
                    continue;
                }
                // A big load in a small market fetches less.
                let worth = (fetched * self.glut_at(to, g, there, units * survive, level) - toll) * survive * safe;
                let profit = gain(worth);
                if profit > 0.0 {
                    options.push((profit / (span + lay), to, g, worth));
                }
            }
        }
        options
    }

    /// The length of a trip as its costs and takings reckon it.
    pub(crate) fn span(&self, route: &map::Route) -> f64 {
        if self.config.market.sub_day_routes {
            route.span
        } else {
            f64::from(route.days)
        }
    }

    /// The chance of coming through a trip with this peril a day.
    pub(crate) fn safe_over(&self, peril: f64, days: u32, span: f64) -> f64 {
        if self.config.market.sub_day_routes {
            (1.0 - peril).powf(span)
        } else {
            (1.0 - peril).powi(days as i32)
        }
    }

    /// Counts a load a trader takes out of a town.
    fn note_taken(&mut self, here: usize, g: usize, units: f64) {
        if self.config.market.offtake_days > 0.0 && self.settlements[here].outside.is_none() {
            let goods = self.config.goods.len();
            let town = &mut self.settlements[here];
            town.taken.resize(goods, 0.0);
            town.taken[g] += units;
        }
    }

    /// Folds the day's loads into each town's usual off-take.
    pub(crate) fn average_offtake(&mut self) {
        let days = self.config.market.offtake_days;
        if days <= 0.0 {
            return;
        }
        let goods = self.config.goods.len();
        for town in self.settlements.iter_mut().filter(|t| t.outside.is_none()) {
            town.taken.resize(goods, 0.0);
            town.offtake.resize(goods, 0.0);
            for (usual, today) in town.offtake.iter_mut().zip(&mut town.taken) {
                *usual += (std::mem::take(today) - *usual) / days.max(1.0);
            }
        }
    }

    fn decide(&mut self, i: usize, here: usize) {
        // One whose home village has emptied settles where they now stand.
        if self.settlements[self.traders[i].home].population == 0 && self.settlements[here].population > 0 {
            self.traders[i].home = here;
        }
        let here_now = self.learn(i, here);
        let goods = self.config.goods.len();
        let prices = here_now.prices.clone();
        let toll = self.config.market.toll;
        let mode = self.traders[i].mode;
        let capacity = self.config.transports[mode].capacity;
        let daily = self.config.transports[mode].cost_per_day;
        let cash = self.traders[i].cash;
        // Towns on the beat that can be reached from here.
        let markets: Vec<(usize, u32, f64)> = self.traders[i]
            .known
            .iter()
            .filter_map(|k| self.routes[mode].get(here, k.0).map(|r| (k.0, r.days, self.span(r))))
            .collect();
        let mut options = self.options(here, &prices, mode, cash, self.traders[i].known.iter().map(|k| (k.0, &k.1)));
        options.extend(self.freight_offers(here, mode));

        // Traders differ: the better an option, the likelier it is picked.
        let choice = self.pick(&options);
        if let Some((_, to, FREIGHT, _)) = choice {
            if self.haul(i, here, to) {
                return;
            }
        } else if let Some((_, to, g, worth)) = choice {
            if !self.claim(i, here) {
                return; // No room to load today.
            }
            let trip_cost = self.routes[mode].get(here, to).map_or(0.0, |r| self.span(r)) * daily;
            if self.take_aboard(i, here, to, g, worth, trip_cost, trip_cost) {
                return;
            }
        }

        // Travel empty if fetching from elsewhere and selling here would pay
        // for both legs.
        let mut fetch: Option<(f64, usize)> = None;
        // Only goods that would fetch more here than the least they could cost
        // anywhere.
        let ask = 2.0 - self.bid();
        let worth_it: Vec<(usize, f64, f64)> = (0..goods)
            .filter_map(|g| {
                let sell = prices[g] * self.bid() * CAUTION;
                let m = &self.config.market;
                let lowest = if m.poor_sell_cheaper { m.coin_factor_min.min(1.0) } else { 1.0 };
                let least = self.config.goods[g].base_price * m.reserve_price * lowest;
                (sell - toll > least * ask).then_some((g, sell, least))
            })
            .collect();
        for &(from, days, span) in markets.iter().filter(|_| !worth_it.is_empty()) {
            let trip_cost = span * daily;
            // Too poor to go there and back and still buy anything.
            if cash <= 2.0 * trip_cost {
                continue;
            }
            let there = self.traders[i].recall(from).unwrap();
            // Nothing is so much cheaper there.
            if !worth_it.iter().any(|&(g, sell, least)| sell - toll > there.prices[g].max(least) * ask) {
                continue;
            }
            let safe = self.safe_over(self.peril(mode, from, here), days, span);
            for &(g, sell, least) in &worth_it {
                let buy = there.prices[g].max(least) * ask;
                if (sell - toll) * safe <= buy {
                    continue;
                }
                let good = &self.config.goods[g];
                let survive = (1.0 - good.spoil).powi(days as i32);
                if (sell - toll) * survive * safe <= buy {
                    continue;
                }
                // Keep back what both legs cost, and allow for robbers on the
                // way home with the load.
                let units = (capacity / good.bulk).min((cash - 2.0 * trip_cost).max(0.0) / buy);
                let lay = self.laytime(mode, from, here, units * good.bulk);
                let rate = |sell: f64| (((sell - toll) * survive * safe - buy) * units - 2.0 * trip_cost - lay * self.resting(mode)) / (2.0 * span + lay);
                // The load lowers the price, so this is the most it can bring.
                let best = fetch.map_or(0.0, |f| f.0);
                if rate(sell) <= best {
                    continue;
                }
                let rate = rate(sell * self.glut(here, g, &here_now, units * survive));
                if rate > best {
                    fetch = Some((rate, from));
                }
            }
        }
        let home = self.traders[i].home;
        let can_go_home = self.routes[mode].get(here, home).is_some();
        if fetch.is_none() && self.rng.unit() < self.config.traders.wander {
            self.widen_round(i, here);
        }
        let go = match fetch {
            // Not every trader reacts on the same day.
            Some((_, from)) => (self.rng.unit() < EAGERNESS).then_some(from),
            // Otherwise drift home, and now and then go and see.
            None if can_go_home && self.rng.unit() < EAGERNESS => Some(home),
            None if !markets.is_empty() && self.rng.unit() < CURIOSITY => {
                Some(markets[self.rng.below(markets.len())].0)
            }
            None => None,
        };
        if let Some(to) = go {
            if self.config.market.fetch_backhaul && fetch.is_some_and(|f| f.1 == to) && self.backhaul(i, here, to) {
                return;
            }
            // Better than going there empty.
            if !self.haul(i, here, to) {
                self.set_out(i, here, to);
            }
        }
    }

    /// Fills the hold while each extra lot still looks profitable, keeping
    /// `keep` coin back, and sets out if the load should gain more than
    /// `cover`. Otherwise the goods are handed back.
    #[allow(clippy::too_many_arguments)]
    fn take_aboard(&mut self, i: usize, here: usize, to: usize, g: usize, worth: f64, keep: f64, cover: f64) -> bool {
        let toll = self.config.market.toll;
        let capacity = self.config.transports[self.traders[i].mode].capacity;
        let room = (capacity / self.config.goods[g].bulk).min(self.to_spare(here, to, g));
        let (mut bought, mut spent) = (0.0, 0.0);
        while room - bought > 1e-9 && self.asking(here, g) < worth {
            // Keep back the toll for taking the load out.
            let budget = self.traders[i].cash - keep - spent - toll / 2.0 * (bought + 1.0);
            let (got, cost) = self.draw(here, g, (room - bought).min((room * 0.01).max(1.0)), budget, true);
            if got <= 1e-9 {
                break;
            }
            bought += got;
            spent += cost;
        }
        // What the stall would not give cheaply enough, a ship may take from
        // the warehouse.
        let (mut stored, mut owed) = (0.0, 0.0);
        if let Some((amount, price)) = self.wholesale(i, here, g) {
            let budget = self.traders[i].cash - keep - spent - toll / 2.0 * bought;
            if price < worth {
                stored = amount.min(room - bought).min(budget / (price + toll / 2.0)).max(0.0);
                owed = stored * price;
                bought += stored;
                spent += owed;
                self.settlements[here].merchants.stock[g] -= stored;
            }
        }
        let mode = self.traders[i].mode;
        let cover = cover + self.laytime(mode, here, to, bought * self.config.goods[g].bulk) * self.resting(mode);
        if bought > 0.0 && worth * bought - spent > cover {
            self.settlements[here].merchants.cash += owed;
            self.traders[i].cash -= spent;
            if self.settlements[here].outside.is_none() {
                let out = self.pay(i, here, toll / 2.0 * bought);
                self.pay_porters(here, out);
            }
            self.traders[i].cargo = Some((g, bought));
            self.traders[i].paid = spent / bought;
            self.traders[i].full_hold = spent / bought / self.config.goods[g].bulk.max(1e-9) * self.config.transports[self.traders[i].mode].capacity;
            self.traders[i].busy = self.day;
            self.settlements[here].loads += bought * self.config.goods[g].bulk;
            self.note_taken(here, g, bought);
            self.moves.push(Move::Loaded { town: here, trader: i, good: g, amount: bought });
            if self.settlements[here].outside.is_some() {
                self.totals.imported[g] += bought;
            }
            let mut laden = bought * self.config.goods[g].bulk;
            if self.config.market.mixed_cargo && self.config.transports[self.traders[i].mode].quay {
                laden += self.fill_hold(i, here, to, g, laden, keep);
            }
            laden += self.take_freight(i, here, to, (capacity - laden).max(0.0));
            self.load_up(i, here, to, laden);
            return true;
        }
        // Not worth it after all: hand the goods back.
        self.settlements[here].stock[g] += bought - stored;
        self.settlements[here].market_cash -= spent - owed;
        self.settlements[here].merchants.stock.get_mut(g).map(|held| *held += stored);
        false
    }

    /// Leaves with a load, once it is in: one too large for the day keeps them.
    fn load_up(&mut self, i: usize, here: usize, to: usize, laden: f64) {
        let day = self.handled_in_a_day(self.traders[i].mode, here);
        if day > 0.0 {
            self.traders[i].handling += laden;
            if self.traders[i].handling > day {
                self.traders[i].handling -= day;
                self.traders[i].bound = Some(to);
                return;
            }
            self.traders[i].handling = 0.0;
        }
        self.set_out(i, here, to);
    }

    /// What carrying others' goods from here would earn a day, for each town
    /// they are bound for, as `options` tells it for a trader's own.
    fn freight_offers(&self, here: usize, mode: usize) -> Vec<(f64, usize, usize, f64)> {
        let mut bound: std::collections::BTreeMap<usize, (f64, f64)> = Default::default();
        for x in self.shipments.iter().filter(|x| x.by == Carrier::Waiting && x.from == here) {
            let all = bound.entry(x.to).or_default();
            all.0 += x.amount * self.config.goods[x.good].bulk;
            all.1 += x.fee;
        }
        let transport = &self.config.transports[mode];
        let offer = |(to, (bulk, fee)): (usize, (f64, f64))| {
            let span = self.span(self.routes[mode].get(here, to)?);
            let load = bulk.min(transport.capacity);
            let lay = self.laytime(mode, here, to, load);
            let profit = fee * load / bulk.max(1e-9) - span * transport.cost_per_day - lay * self.resting(mode);
            (profit > 0.0).then_some((profit / (span + lay), to, FREIGHT, 0.0))
        };
        bound.into_iter().filter_map(offer).collect()
    }

    /// Takes others' goods bound for a town aboard, as far as there is room.
    /// Returns their bulk.
    fn take_freight(&mut self, i: usize, here: usize, to: usize, room: f64) -> f64 {
        if self.config.market.freight_waits == 0 {
            return 0.0;
        }
        let (mut taken, mut chief) = (0.0, (0, 0.0));
        for k in 0..self.shipments.len() {
            let x = &mut self.shipments[k];
            if x.by != Carrier::Waiting || x.from != here || x.to != to || room - taken <= 1e-6 {
                continue;
            }
            let bulk = x.amount * self.config.goods[x.good].bulk;
            let share = ((room - taken) / bulk.max(1e-9)).min(1.0);
            if share < 1.0 {
                // The rest waits for the next.
                let mut rest = x.clone();
                rest.amount *= 1.0 - share;
                rest.fee *= 1.0 - share;
                x.amount -= rest.amount;
                x.fee -= rest.fee;
                self.shipments.push(rest);
            }
            let x = &mut self.shipments[k];
            x.by = Carrier::Trader(i);
            taken += bulk * share;
            if bulk * share > chief.1 {
                chief = (x.good, bulk * share);
            }
        }
        if taken > 0.0 {
            self.traders[i].freight = Some((chief.0, taken));
            self.settlements[here].loads += taken;
        }
        taken
    }

    /// Goes to a town with nothing but others' goods. False if there are none
    /// for it, or no place to load.
    fn haul(&mut self, i: usize, here: usize, to: usize) -> bool {
        let offered = |x: &Shipment| x.by == Carrier::Waiting && x.from == here && x.to == to;
        if !self.shipments.iter().any(offered) || !self.claim(i, here) {
            return false;
        }
        let room = self.config.transports[self.traders[i].mode].capacity;
        let laden = self.take_freight(i, here, to, room);
        self.traders[i].busy = self.day;
        self.load_up(i, here, to, laden);
        true
    }

    /// The shipments a trader has aboard, which are theirs no longer.
    pub(crate) fn hand_over(&mut self, i: usize) -> Vec<Shipment> {
        if self.traders[i].freight.take().is_none() {
            return Vec::new();
        }
        let (aboard, others) = std::mem::take(&mut self.shipments).into_iter().partition(|x| x.by == Carrier::Trader(i));
        self.shipments = others;
        aboard
    }

    /// Lands others' goods and is paid for them, if there is a place to unload.
    fn unload_freight(&mut self, i: usize, here: usize) -> bool {
        if !self.claim(i, here) {
            return false;
        }
        self.traders[i].handling += self.traders[i].freight_bulk();
        for x in self.hand_over(i) {
            self.land(&x);
            self.traders[i].cash += x.fee;
        }
        true
    }

    /// Adds other goods for the same port to a load already aboard, the most
    /// gainful first, while the hold and the coin last. Returns the bulk added.
    fn fill_hold(&mut self, i: usize, here: usize, to: usize, first: usize, used: f64, keep: f64) -> f64 {
        let mode = self.traders[i].mode;
        let Some((days, span)) = self.routes[mode].get(here, to).map(|r| (r.days, self.span(r))) else { return 0.0 };
        let Some(there) = self.traders[i].recall(to).cloned() else { return 0.0 };
        let safe = self.safe_over(self.peril(mode, here, to), days, span);
        let toll = self.config.market.toll;
        let capacity = self.config.transports[mode].capacity;
        let mut tried = vec![false; self.config.goods.len()];
        tried[first] = true;
        let mut free = capacity - used;
        while free > 1e-6 {
            let mut best: Option<(f64, usize, f64)> = None;
            for (g, good) in self.config.goods.iter().enumerate().filter(|x| !tried[x.0]) {
                let price = self.asking(here, g);
                let units = (free / good.bulk).min((self.traders[i].cash - keep).max(0.0) / price).min(self.for_sale(here, g)).min(self.to_spare(here, to, g));
                if units <= 1e-9 {
                    continue;
                }
                let survive = (1.0 - good.spoil).powi(days as i32);
                let worth = (there.prices[g] * self.bid() * CAUTION * self.glut(to, g, &there, units * survive) - toll) * survive * safe;
                let gain = (worth - price) * units;
                if gain > best.map_or(0.0, |b| b.0) {
                    best = Some((gain, g, worth));
                }
            }
            let Some((_, g, worth)) = best else { break };
            tried[g] = true;
            let bulk = self.config.goods[g].bulk;
            let room = (free / bulk).min(self.to_spare(here, to, g));
            let (mut bought, mut spent) = (0.0, 0.0);
            while room - bought > 1e-9 && self.asking(here, g) < worth {
                let budget = self.traders[i].cash - keep - spent - toll / 2.0 * (bought + 1.0);
                let (got, cost) = self.draw(here, g, (room - bought).min((room * 0.01).max(1.0)), budget, true);
                if got <= 1e-9 {
                    break;
                }
                bought += got;
                spent += cost;
            }
            if bought <= 1e-9 {
                continue;
            }
            self.traders[i].cash -= spent;
            if self.settlements[here].outside.is_none() {
                let out = self.pay(i, here, toll / 2.0 * bought);
                self.pay_porters(here, out);
            } else {
                self.totals.imported[g] += bought;
            }
            self.traders[i].extra.push((g, bought, spent / bought));
            free -= bought * bulk;
            self.settlements[here].loads += bought * bulk;
            self.note_taken(here, g, bought);
            self.moves.push(Move::Loaded { town: here, trader: i, good: g, amount: bought });
        }
        capacity - used - free
    }

    /// What a town's merchants would sell a ship or train from store, beyond a
    /// few days' use, and at what price a unit.
    fn wholesale(&self, i: usize, here: usize, g: usize) -> Option<(f64, f64)> {
        let rules = self.config.merchants.as_ref().filter(|r| r.sell_to_ships)?;
        let carrier = &self.config.transports[self.traders[i].mode];
        let town = &self.settlements[here];
        if !(carrier.quay || carrier.needs.is_some()) || town.outside.is_some() {
            return None;
        }
        let held = *town.merchants.stock.get(g)?;
        let amount = held - town.daily[g] * rules.lot_days;
        let price = town.merchants.usual[g] * rules.sell_above * (1.0 + self.config.market.margin / 2.0);
        // Only once the stall is as dear as they are.
        (amount > 1e-9 && self.asking(here, g) >= price).then_some((amount, price))
    }

    /// On the way to fetch a load, takes along whatever pays its own handling
    /// there, without spending what the fetching needs.
    fn backhaul(&mut self, i: usize, here: usize, to: usize) -> bool {
        let mode = self.traders[i].mode;
        let Some((days, span)) = self.routes[mode].get(here, to).map(|r| (r.days, self.span(r))) else { return false };
        let both_ways = 2.0 * span * self.config.transports[mode].cost_per_day;
        let spare = self.traders[i].cash - both_ways;
        if spare <= 0.0 {
            return false;
        }
        let safe = self.safe_over(self.peril(mode, here, to), days, span);
        let toll = self.config.market.toll;
        let capacity = self.config.transports[mode].capacity;
        let Some(there) = self.traders[i].recall(to) else { return false };
        let mut best: Option<(f64, usize, f64)> = None;
        for (g, good) in self.config.goods.iter().enumerate() {
            let price = self.asking(here, g);
            let units = (capacity / good.bulk).min(spare * 0.5 / price).min(self.for_sale(here, g)).min(self.to_spare(here, to, g));
            if units <= 1e-9 {
                continue;
            }
            let survive = (1.0 - good.spoil).powi(days as i32);
            let worth = (there.prices[g] * self.bid() * CAUTION * self.glut(to, g, there, units * survive) - toll) * survive * safe;
            let gain = (worth - price) * units;
            if gain > best.map_or(0.0, |b| b.0) {
                best = Some((gain, g, worth));
            }
        }
        let Some((_, g, worth)) = best else { return false };
        // Half of what is spare stays for the load to be fetched.
        let keep = both_ways + spare * 0.5;
        self.claim(i, here) && self.take_aboard(i, here, to, g, worth, keep, 0.0)
    }

    /// Takes a town heard of in this market onto a trader's round, in place
    /// of another.
    fn widen_round(&mut self, i: usize, here: usize) {
        let (mode, home) = (self.traders[i].mode, self.traders[i].home);
        let known = &self.traders[i].known;
        let heard: Vec<usize> = (0..self.settlements.len())
            .filter(|&t| self.gossip[here][t].day > 0 && (self.settlements[t].population > 0 || self.settlements[t].outside.is_some()))
            .filter(|&t| self.routes[mode].get(here, t).is_some() && known.iter().all(|k| k.0 != t))
            .collect();
        // A ship keeps its markets abroad.
        let old: Vec<usize> = (0..known.len()).filter(|&k| known[k].0 != home && known[k].0 != here && self.settlements[known[k].0].outside.is_none()).collect();
        if heard.is_empty() || old.is_empty() {
            return;
        }
        let town = heard[self.rng.below(heard.len())];
        let drop = old[self.rng.below(old.len())];
        self.traders[i].known[drop] = (town, self.gossip[here][town].clone());
    }

    pub(crate) fn pick(&mut self, options: &[(f64, usize, usize, f64)]) -> Option<(f64, usize, usize, f64)> {
        let total: f64 = options.iter().map(|o| o.0 * o.0).sum();
        let mut mark = self.rng.unit() * total;
        for &o in options {
            mark -= o.0 * o.0;
            if mark <= 0.0 {
                return Some(o);
            }
        }
        options.last().copied()
    }
}

#[cfg(test)]
mod freight {
    use super::*;

    fn world() -> World {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        c.market.cargoes_travel = true;
        c.market.freight_waits = 5;
        (c.bandits.chance_per_day, c.bandits.sea_chance) = (0.0, 0.0);
        World::new(c)
    }

    #[test]
    fn a_trader_is_paid_for_what_they_deliver() {
        let mut w = world();
        let (i, from) = w.traders.iter().enumerate().find_map(|(i, t)| if let Place::At(s) = t.place { Some((i, s)) } else { None }).unwrap();
        let mode = w.traders[i].mode;
        let to = (0..w.settlements.len()).find(|&t| t != from && w.settlements[t].outside.is_none() && w.routes[mode].get(from, t).is_some()).unwrap();
        // Twice what the vehicle holds.
        let amount = 2.0 * w.config.transports[mode].capacity / w.config.goods[0].bulk;
        w.shipments.clear();
        w.send(Shipment { from, to, good: 0, amount, arrives: 0, stored: false, days: 3, fee: 10.0, by: Carrier::Waiting, tithe: false });
        assert!(w.freight_offers(from, mode).iter().any(|o| o.1 == to));
        let (coin, all, cash, stock) = (w.total_money(), w.goods_in_world(0), w.traders[i].cash, w.settlements[to].stock[0]);
        (w.traders[i].cargo, w.settlements[from].stalls_used, w.settlements[from].berths_used) = (None, 0, 0);
        assert!(w.haul(i, from, to));
        assert_eq!(w.shipments.iter().filter(|x| x.by == Carrier::Waiting).map(|x| x.amount).sum::<f64>(), amount / 2.0);
        (w.settlements[to].stalls_used, w.settlements[to].berths_used) = (0, 0);
        assert!(w.unload_freight(i, to));
        assert!((w.traders[i].cash - cash - 5.0).abs() < 1e-9);
        assert!((w.settlements[to].stock[0] - stock - amount / 2.0).abs() < 1e-9);
        assert!(w.traders[i].freight.is_none());
        assert!((w.total_money() - coin).abs() < 1e-6 && (w.goods_in_world(0) - all).abs() < 1e-6);
        // Nobody comes for the rest, so that the supplier's people take it.
        w.day += 5;
        w.land_cargoes();
        assert!(w.shipments.iter().all(|x| x.by == Carrier::Suppliers && x.fee == 0.0));
        assert!((w.total_money() - coin).abs() < 1e-6);
    }

    #[test]
    fn traders_carry_freight_and_no_coin_goes_astray() {
        let mut w = world();
        let coin = w.total_money() - w.totals.minted;
        let mut carried = 0;
        for _ in 0..400 {
            w.step();
            carried += w.traders.iter().filter(|t| t.freight.is_some()).count();
            for (i, t) in w.traders.iter().enumerate() {
                let aboard: f64 = w.shipments.iter().filter(|x| x.by == Carrier::Trader(i)).map(|x| x.amount * w.config.goods[x.good].bulk).sum();
                assert!((aboard - t.freight_bulk()).abs() < 1e-6);
                assert!(aboard + t.lots().map(|(g, n, _)| n * w.config.goods[g].bulk).sum::<f64>() < w.config.transports[t.mode].capacity * 1.001);
            }
        }
        assert!(carried > 0, "nobody carried freight");
        assert!((w.total_money() - w.totals.minted - coin).abs() < 1e-3);
    }
}
