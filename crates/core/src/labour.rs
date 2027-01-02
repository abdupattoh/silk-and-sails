//! Households by trade. Each town's people are divided among the industries
//! it has. A trade makes only as much as its people can work, earns what its
//! industry sells beyond the cost of inputs, and buys from its own purse.
//! Every so often some move from poorly paid work to better.
//!
//! `household_cash` stays the town's total; the purses divide it up. Coin that
//! reaches the town in other ways (tolls, travellers, relief) is shared out by
//! head, and coin that leaves it comes out of the purses in proportion.

use serde::{Deserialize, Serialize};
use crate::books::Holder;
use crate::World;

/// The people of one trade in one town, in step with `sites`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Group {
    pub people: f64,
    pub purse: f64,
    /// Coin earned a head a day, smoothed over about a month.
    pub earns: f64,
    /// Share of their meals eaten yesterday.
    pub fed: f64,
    /// Wages taken home since the purses were last made up.
    pub(crate) takings: f64,
    /// Share of meals missed of late, over `people.memory_days`.
    pub hungry: f64,
    /// Food of their own making set by for the table: which good, how much.
    pub(crate) kept: (usize, f64),
}

impl Group {
    /// `n` newcomers bring their hunger with them. Call before they are counted.
    pub(crate) fn join(&mut self, n: f64, hungry: f64) {
        self.hungry += (hungry - self.hungry) * n / (self.people + n).max(1e-9);
    }
}

/// A town's services over one day.
pub(crate) struct ServiceDay {
    fee: Vec<f64>,
    /// Servings still to be had.
    left: Vec<f64>,
    wanted: Vec<f64>,
    served: Vec<f64>,
}

/// Food that loses more than this a day is tithed in coin.
const KEEPS: f64 = 0.01;

impl World {
    /// Units a day one worker of a trade can make.
    pub fn per_worker(&self, s: usize, recipe: usize) -> f64 {
        // What is lost carrying it in from the fields.
        self.config.recipes[recipe].per_worker * self.holdings.get(s).map_or(1.0, |h| h.near[recipe])
    }

    /// Those of a trade's households who work.
    pub fn workers(&self, s: usize, w: usize) -> f64 {
        self.settlements[s].groups[w].people * self.at_work_share()
    }

    /// Farm people who sit at a home craft today, for want of field work. Notes
    /// what part of the craft's hands they are, over about a month, as it is
    /// paid for later than it is done.
    pub(crate) fn lend_cottagers(&mut self, s: usize, w: usize) -> f64 {
        let give = self.config.labour.cottage;
        if give <= 0.0 || !self.config.recipes[self.settlements[s].sites[w].recipe].cottage {
            return 0.0;
        }
        let winter = self.winter();
        let resting: f64 = (0..self.settlements[s].sites.len()).filter(|&k| self.in_fields(s, k)).map(|k| {
            let recipe = &self.config.recipes[self.settlements[s].sites[k].recipe];
            self.workers(s, k) * (1.0 - recipe.winter) * winter
        }).sum();
        let rooms: f64 = self.settlements[s].sites.iter().filter(|x| self.config.recipes[x.recipe].cottage).map(|x| x.capacity).sum();
        let lent = resting * give * self.settlements[s].sites[w].capacity / rooms.max(1e-9);
        let share = lent / (lent + self.workers(s, w)).max(1e-9);
        let site = &mut self.settlements[s].sites[w];
        site.lent += (share - site.lent) / 30.0;
        lent
    }

    /// Whether a trade works the land and rests in part when winter comes.
    fn in_fields(&self, s: usize, w: usize) -> bool {
        let recipe = &self.config.recipes[self.settlements[s].sites[w].recipe];
        !recipe.land.is_empty() && recipe.winter < 1.0
    }

    /// The share of a trade's people who work. Owners do no trade's work, so
    /// the others do the town's `workforce` between them.
    pub(crate) fn at_work_share(&self) -> f64 {
        (self.config.labour.workforce / (1.0 - self.owner_share())).min(1.0)
    }

    fn owner_share(&self) -> f64 {
        self.config.ownership.as_ref().map_or(0.0, |o| self.config.tiers[o.tier].share)
    }

    /// Where a town's owners stand among its groups: after trades and services.
    pub fn owners(&self, s: usize) -> Option<usize> {
        self.config.ownership.as_ref()?;
        Some(self.settlements[s].sites.len() + self.config.services.len())
    }

    /// The service of those who buy and sell for a living, if the pack has one.
    pub(crate) fn dealers(&self) -> Option<(usize, &crate::config::Dealers)> {
        self.config.services.iter().enumerate().find_map(|(i, x)| x.dealers.as_ref().map(|d| (i, d)))
    }

    /// Their part of what trade gained here. Returns what is left for the owners.
    fn pay_dealers(&mut self, s: usize, coin: f64) -> f64 {
        let Some((i, share)) = self.dealers().map(|(i, d)| (i, d.share)) else { return coin };
        let k = self.settlements[s].sites.len() + i;
        let part = coin * share;
        // What they could earn draws the first of them.
        self.settlements[s].dealt += part;
        if self.settlements[s].groups[k].people < 1.0 {
            return coin;
        }
        self.pay_group(s, k, part);
        coin - part
    }

    /// Marks coin already in the town as the owners'.
    pub(crate) fn to_owners(&mut self, s: usize, coin: f64, from: crate::From) {
        let gains = coin > 0.0 && matches!(from, crate::From::Market | crate::From::Carriers | crate::From::Merchants);
        let coin = if gains { self.pay_dealers(s, coin) } else { coin };
        if let Some(k) = self.owners(s) {
            let group = &mut self.settlements[s].groups[k];
            // Owners pay what they can; the rest falls on the town at large
            // when the purses are next made up.
            let coin = coin.max(-group.purse.max(0.0));
            group.purse += coin;
            group.takings += coin;
            self.totals.owners_from[from as usize] += coin;
        }
    }

    /// The part of rents, in coin the households of a place hold, that its great
    /// families spend in the capital. Returns what was sent.
    fn rent_to_capital(&mut self, s: usize, rent: f64) -> f64 {
        let share = self.config.ownership.as_ref().map_or(0.0, |o| o.rent_in_capital);
        let Some(seat) = self.lords.first().map(|l| l.seat).filter(|&c| share > 0.0 && c != s && self.settlements[c].population > 0) else { return 0.0 };
        let sent = (rent * share).clamp(0.0, self.settlements[s].household_cash.max(0.0));
        self.hand(Holder::Households(s), Holder::Households(seat), sent);
        self.to_owners(seat, sent, crate::From::Land);
        sent
    }

    /// Owners elsewhere who paid for part of a workshop have their share of what
    /// its owners earn. Returns what was sent.
    fn pay_backers(&mut self, s: usize, w: usize, owned: f64) -> f64 {
        let from = if self.config.recipes[self.settlements[s].sites[w].recipe].land.is_empty() { crate::From::Works } else { crate::From::Land };
        let mut sent = 0.0;
        for i in 0..self.settlements[s].sites[w].backers.len() {
            let (to, share) = self.settlements[s].sites[w].backers[i];
            if self.settlements[to].population == 0 {
                continue;
            }
            let coin = (owned * share).clamp(0.0, self.settlements[s].household_cash.max(0.0));
            self.hand(Holder::Households(s), Holder::Households(to), coin);
            self.to_owners(to, coin, from);
            sent += coin;
        }
        sent
    }

    /// The lord whose land a town stands on: the one seated nearest.
    pub(crate) fn landlord(&self, s: usize) -> Option<usize> {
        if self.settlements[s].outside.is_some() {
            return None;
        }
        let at = self.map.xy(self.settlements[s].tile);
        (0..self.lords.len()).min_by_key(|&l| {
            let seat = self.map.xy(self.settlements[self.lords[l].seat].tile);
            (at.0 - seat.0).pow(2) + (at.1 - seat.1).pow(2)
        })
    }

    /// Of what a trade's industry earns, the shares for the lord and the owners.
    fn dues(&self, s: usize, w: usize) -> (f64, f64) {
        let Some(o) = &self.config.ownership else { return (0.0, 0.0) };
        let land = !self.config.recipes[self.settlements[s].sites[w].recipe].land.is_empty();
        let rent = if land && !self.lords.is_empty() { o.land_rent } else { 0.0 };
        // Only what is tithed is short of the tithe: not crafts, nor the seat.
        let tithe = self.tithe_from(s, w).map_or(0.0, |t| t.1);
        // What of the tithe stays with the parson and squire of the place.
        let home = if land && !self.lords.is_empty() { o.tithe_in(self.year()) * o.tithe_at_home } else { 0.0 };
        (rent, (1.0 - rent - tithe - home).max(0.0) * o.capital_share + home)
    }

    /// Where a trade's tithe goes and what share it is: only what the land
    /// earns is tithed, and at the seat itself it never leaves.
    fn tithe_from(&self, s: usize, w: usize) -> Option<(usize, f64)> {
        let o = self.config.ownership.as_ref()?;
        let share = o.tithe_in(self.year()) * (1.0 - o.tithe_at_home);
        if share <= 0.0 || self.config.recipes[self.settlements[s].sites[w].recipe].land.is_empty() {
            return None;
        }
        let seat = self.lords[self.landlord(s)?].seat;
        (seat != s && self.settlements[seat].population > 0).then_some((seat, share))
    }

    /// The same, where it is taken as sheaves and not as coin.
    pub(crate) fn tithe_in_kind(&self, s: usize, w: usize) -> Option<(usize, f64)> {
        let good = &self.config.goods[self.config.recipes[self.settlements[s].sites[w].recipe].output_id];
        let on = self.config.ownership.as_ref()?.tithe_in_kind && good.food > 0.0 && good.spoil <= KEEPS;
        let (seat, share) = self.tithe_from(s, w).filter(|_| on)?;
        self.carriage(seat, s, 0.0).map(|_| (seat, share))
    }

    /// The share of a trade's earnings that stays with those who work and own
    /// it, after the lord's rent and tithe.
    pub(crate) fn kept_share_of(&self, s: usize, w: usize) -> f64 {
        let tithe = self.tithe_from(s, w).map_or(0.0, |t| t.1);
        (1.0 - self.dues(s, w).0 - tithe).max(0.0)
    }

    pub(crate) fn owners_share_of(&self, s: usize, w: usize) -> f64 {
        self.dues(s, w).1
    }

    /// The most a day that a town's land would let an industry make, or `None`
    /// for work that needs no land. For measuring only.
    pub fn land_room(&self, s: usize, recipe: usize) -> Option<f64> {
        (!self.config.recipes[recipe].land.is_empty()).then(|| self.holdings[s].land[recipe])
    }

    /// Workers busy giving a service on the last day.
    pub fn serving(&self, s: usize, i: usize) -> f64 {
        self.settlements[s].served.get(i).map_or(0.0, |n| n / self.config.services[i].per_worker)
    }

    /// Coin one serving costs here: so many meals of the cheapest food on sale.
    fn service_fee(&self, s: usize, i: usize) -> f64 {
        if self.config.services[i].per_load > 0.0 {
            // Half the toll at each gate: in and out.
            return self.config.market.toll / 2.0;
        }
        if let Some(d) = &self.config.services[i].dealers {
            let (all, heads) = self.settlements[s].groups.iter().fold((0.0, 0.0), |a, g| (a.0 + g.earns * g.people, a.1 + g.people));
            return d.pay * all / f64::max(heads, 1e-9) / self.at_work_share() / self.config.services[i].per_worker;
        }
        self.cheapest_meal(s) * self.config.services[i].fee_meals
    }

    /// Coin a meal of the cheapest food costs here.
    pub(crate) fn cheapest_meal(&self, s: usize) -> f64 {
        let level = self.money_level(s);
        let meal = |on_sale: bool| {
            self.config
                .goods
                .iter()
                .enumerate()
                .filter(|(g, good)| good.food > 0.0 && (!on_sale || self.settlements[s].stock[*g] > 1e-6))
                .map(|(g, good)| if on_sale { self.price_where(s, g, self.settlements[s].stock[g], level) / good.food } else { good.base_price / good.food })
                .fold(f64::INFINITY, f64::min)
        };
        let cheapest = Some(meal(true)).filter(|m| m.is_finite()).unwrap_or_else(|| meal(false));
        if cheapest.is_finite() { cheapest } else { 0.0 }
    }

    pub(crate) fn service_day(&self, s: usize) -> ServiceDay {
        let n = self.config.services.len();
        let first = self.settlements[s].sites.len();
        ServiceDay {
            fee: (0..n).map(|i| self.service_fee(s, i)).collect(),
            left: (0..n).map(|i| self.workers(s, first + i) * self.config.services[i].per_worker).collect(),
            wanted: vec![0.0; n],
            served: vec![0.0; n],
        }
    }

    /// `count` households of one tier and trade, with this much coin
    /// for them, buy services. It goes to the purses of those who serve, and is
    /// returned.
    pub(crate) fn buy_services(&mut self, s: usize, w: usize, t: usize, count: f64, more: f64, coin: f64, day: &mut ServiceDay) -> f64 {
        let services = &self.config.services;
        let income = self.settlements[s].groups[w].earns.max(0.0) * count;
        let wants: Vec<f64> = (0..services.len())
            .map(|i| {
                let usual = count * services[i].by_tier[t] * more;
                let share = services[i].income_by_tier[t];
                if share > 0.0 { usual.max(income * share / day.fee[i].max(1e-9)) } else { usual }
            })
            .collect();
        let cost: f64 = wants.iter().zip(&day.fee).map(|(n, fee)| n * fee).sum();
        if cost <= 0.0 {
            return 0.0;
        }
        let share = (coin / cost).min(1.0);
        let mut all = 0.0;
        let first = self.settlements[s].sites.len();
        for i in 0..day.fee.len() {
            let wanted = wants[i] * share;
            day.wanted[i] += wanted;
            let got = wanted.min(day.left[i]);
            let paid = got * day.fee[i];
            day.left[i] -= got;
            day.served[i] += got;
            self.settlements[s].groups[w].purse -= paid;
            self.pay_group(s, first + i, paid);
            all += paid;
        }
        all
    }

    pub(crate) fn note_services(&mut self, s: usize, day: ServiceDay) {
        for i in 0..day.wanted.len() {
            if !self.config.services[i].demand.is_empty() {
                self.note_service(s, i, day.wanted[i], day.served[i]);
            }
        }
    }

    fn note_service(&mut self, s: usize, i: usize, wanted: f64, served: f64) {
        let town = &mut self.settlements[s];
        town.service_wanted[i] += (wanted - town.service_wanted[i]) / 30.0;
        town.served[i] = served;
    }

    /// The most a town's people can give of a service in a day.
    fn service_room(&self, s: usize, i: usize) -> f64 {
        self.workers(s, self.settlements[s].sites.len() + i) * self.config.services[i].per_worker
    }

    /// Kilometres a load goes through a town's streets: further in a bigger
    /// town, and up to 45% less once they are paved.
    pub fn street_km(&self, s: usize) -> f64 {
        let town = &self.settlements[s];
        let paved = self.config.works.iter().zip(&town.works).filter(|(w, _)| w.paves).map(|(_, &built)| built).fold(0.0, f64::max);
        (0.3 + 0.12 * town.houses.max(0.0).sqrt()) * (1.0 - 0.45 * paved.min(1.0))
    }

    /// A workshop has `loads` carried to market and pays for it out of what
    /// they sold for. Returns the coin paid.
    pub(crate) fn carry_to_market(&mut self, s: usize, loads: f64, earned: f64) -> f64 {
        let Some(i) = self.config.services.iter().position(|x| x.street_fee > 0.0) else { return 0.0 };
        let first = self.settlements[s].sites.len();
        if self.settlements[s].groups[first + i].people < 1.0 {
            // Nobody to hire: they carry it themselves.
            self.settlements[s].loads += loads;
            return 0.0;
        }
        self.settlements[s].loads += loads;
        // Never more than a tenth of the sale.
        let fee = (loads * self.street_km(s) * self.config.services[i].street_fee).min(earned * 0.1);
        self.settlements[s].household_cash += fee;
        self.pay_group(s, first + i, fee);
        fee
    }

    /// The day's loading and unloading.
    pub(crate) fn note_loads(&mut self, s: usize) {
        let loads = std::mem::take(&mut self.settlements[s].loads);
        for i in 0..self.config.services.len() {
            let far = if self.config.services[i].street_fee > 0.0 { self.street_km(s) } else { 1.0 };
            let wanted = loads * far * self.config.services[i].per_load;
            if self.config.services[i].per_load > 0.0 {
                self.note_service(s, i, wanted, wanted.min(self.service_room(s, i)));
            }
        }
    }

    /// Those who handle loads get a toll just paid into the town.
    pub(crate) fn pay_porters(&mut self, s: usize, toll: f64) {
        let Some(i) = self.config.services.iter().position(|x| x.per_load > 0.0) else { return };
        let first = self.settlements[s].sites.len();
        // With nobody to do the work, the toll is shared by head like other coin.
        if self.settlements[s].groups[first + i].people >= 1.0 {
            self.pay_group(s, first + i, toll);
        }
    }

    /// Coin already in the town's household cash, earned by one group. As with
    /// the industries, part goes round the town and is left to be shared out.
    fn pay_group(&mut self, s: usize, k: usize, coin: f64) {
        let own = coin * (1.0 - self.config.labour.shared_income);
        let group = &mut self.settlements[s].groups[k];
        group.purse += own;
        group.takings += own;
    }

    /// Pays for building work: the builders where there are any, and other
    /// working households where there are none.
    pub(crate) fn pay_builders(&mut self, s: usize, coin: f64) {
        let first = self.settlements[s].sites.len();
        let builders = self
            .config
            .services
            .iter()
            .position(|x| x.houses.is_some())
            .filter(|&i| self.settlements[s].groups[first + i].people >= 1.0);
        if let Some(i) = builders {
            // Their work is called for, as much as the coin would buy.
            let servings = coin / self.service_fee(s, i).max(1e-9);
            self.settlements[s].service_wanted[i] += servings / 30.0;
            self.pay_group(s, first + i, coin);
            return;
        }
        let owners = self.owners(s);
        let groups = &mut self.settlements[s].groups;
        let hands: f64 = groups.iter().enumerate().filter(|g| Some(g.0) != owners).map(|g| g.1.people).sum();
        for (k, group) in groups.iter_mut().enumerate() {
            if Some(k) != owners && hands > 0.0 {
                let pay = coin * group.people / hands;
                group.purse += pay;
                group.takings += pay;
            }
        }
    }

    /// Households keep their houses up and build more where people lack them.
    /// Builders need materials from the market; houses that go without decay.
    pub(crate) fn build(&mut self, s: usize) {
        for i in 0..self.config.services.len() {
            let Some(h) = self.config.services[i].houses.as_ref() else { continue };
            let (per_house, to_build, share, own_hands) = (h.upkeep, h.build, h.budget, h.own_hands);
            let town = &self.settlements[s];
            let upkeep = town.houses * per_house;
            let short = (f64::from(town.population) / self.config.people.house_size - town.houses).max(0.0);
            // New building is spread over about a month.
            let called_for = upkeep + short * to_build / (self.config.people.review_days as f64);
            let fee = self.service_fee(s, i);
            let material_ids = self.config.services[i].houses.as_ref().map_or_else(Vec::new, |h| h.material_ids.clone());
            let materials: f64 = material_ids.iter().map(|&(g, n)| self.price(s, g) * n).sum();
            // Only coin a household can spare: some is left for food.
            let free = h.keep_per_head.unwrap_or(self.config.tax.free_per_head);
            let spare: Vec<f64> = town.groups.iter().map(|g| (g.purse - free * g.people).max(0.0)).collect();
            let total: f64 = spare.iter().sum();
            let budget = (total * share).min(town.household_cash).max(0.0);
            let mut wanted = called_for.min(budget / (fee + materials).max(1e-9));
            // What could be paid for: builders stay on while timber is late.
            let afforded = wanted;
            for &(g, n) in &material_ids {
                wanted = wanted.min(town.stock[g] / n);
            }
            let done = wanted.min(self.service_room(s, i));
            let mut bought = 0.0;
            for &(g, n) in &material_ids {
                let (got, spent) = self.take(s, g, done * n, budget - bought);
                bought += spent;
                self.totals.used[g] += got;
            }
            let first = self.settlements[s].sites.len();
            let town = &mut self.settlements[s];
            // Those with coin to spare pay for materials and builders alike.
            let pay = (done * fee).min(budget - bought).max(0.0);
            if total > 0.0 {
                for (group, mine) in town.groups.iter_mut().zip(&spare) {
                    group.purse -= (bought + pay) * mine / total;
                }
                town.household_cash -= bought;
            }
            if total > 0.0 {
                self.pay_group(s, first + i, pay);
            }
            let town = &mut self.settlements[s];
            town.upkept = if upkeep > 0.0 { (done / upkeep).min(1.0) } else { 1.0 };
            if own_hands > 0.0 {
                // As many as live by the land.
                let country: f64 = town.sites.iter().zip(&town.groups).filter(|(x, _)| !self.config.recipes[x.recipe].land.is_empty()).map(|(_, g)| g.people).sum();
                let share = (country / f64::from(town.population.max(1))).clamp(0.0, 1.0);
                town.upkept = town.upkept.max(share);
                town.houses += short * share * own_hands / 30.0;
            }
            town.houses -= town.houses * self.config.people.house_decay_per_day * (1.0 - town.upkept);
            let still = (f64::from(town.population) / self.config.people.house_size - town.houses).max(0.0);
            town.houses += ((done - upkeep).max(0.0) / to_build).min(if own_hands > 0.0 { still } else { short });
            self.note_service(s, i, afforded, done);
        }
    }

    /// What a full set of public posts costs a town for a day.
    pub fn posts_bill(&self, s: usize) -> f64 {
        let people = f64::from(self.settlements[s].population);
        self.config
            .services
            .iter()
            .enumerate()
            .filter_map(|(i, x)| x.post.as_ref().map(|p| people * p.per_head * self.service_fee(s, i)))
            .sum()
    }

    /// Each town pays its public posts from its own purse, as far as it goes.
    pub(crate) fn fund_posts(&mut self) {
        let posts: Vec<(usize, f64)> =
            self.config.services.iter().enumerate().filter_map(|(i, x)| x.post.as_ref().map(|p| (i, p.per_head))).collect();
        if posts.is_empty() {
            return;
        }
        for s in 0..self.settlements.len() {
            let people = f64::from(self.settlements[s].population);
            if people <= 0.0 {
                continue;
            }
            let bill = self.posts_bill(s);
            let share = if bill > 0.0 { (self.settlements[s].treasury / bill).clamp(0.0, 1.0) } else { 0.0 };
            let first = self.settlements[s].sites.len();
            for &(i, per_head) in &posts {
                let fee = self.service_fee(s, i);
                let wanted = people * per_head * share;
                let done = wanted.min(self.service_room(s, i));
                let paid = (done * fee).min(self.settlements[s].treasury).max(0.0);
                self.hand(Holder::Chest(s), Holder::Households(s), paid);
                self.pay_group(s, first + i, paid);
                self.note_service(s, i, wanted, done);
            }
        }
    }

    /// Workers that would use all a town's room for an industry.
    pub fn places(&self, s: usize, w: usize) -> f64 {
        let site = &self.settlements[s].sites[w];
        site.capacity / self.per_worker(s, site.recipe).max(1e-9)
    }

    /// Brings the groups into line with the town's people and coin.
    pub(crate) fn settle(&mut self, s: usize) {
        let owners = self.owners(s);
        let by_labour = self.config.labour.owners_share_by_labour;
        let owners_weight = self.config.ownership.as_ref().map_or(1.0, |o| if by_labour { (1.0 - 2.0 * o.capital_share).clamp(0.0, 1.0) } else { 1.0 });
        let town = &mut self.settlements[s];
        let population = f64::from(town.population);
        let count = town.groups.len() as f64;
        let held: f64 = town.groups.iter().map(|g| g.people).sum();
        // Births, deaths and moves fall on every trade alike.
        for group in &mut town.groups {
            group.people = if held > 0.0 { group.people * population / held } else { population / count };
        }
        let town = &mut self.settlements[s];
        let purses: f64 = town.groups.iter().map(|g| g.purse).sum();
        let cash = town.household_cash;
        let share = cash - purses;
        // Who draws on what goes round, by head unless owners draw less.
        let weight = |k: usize| if Some(k) == owners { owners_weight } else { 1.0 };
        let heads: f64 = if owners_weight < 1.0 { town.groups.iter().enumerate().map(|(k, g)| g.people * weight(k)).sum() } else { population };
        for (k, group) in town.groups.iter_mut().enumerate() {
            if population <= 0.0 {
                group.purse = 0.0;
            } else if share >= 0.0 {
                group.purse += share * group.people * weight(k) / heads.max(1e-9);
            } else {
                group.purse *= cash.max(0.0) / purses.max(1e-9);
            }
        }
    }

    /// A trade's industry pays its people. Part of it goes round the town, as
    /// lodging, odd jobs and local services do, and is shared out by head.
    pub(crate) fn earn(&mut self, s: usize, w: usize, coin: f64) {
        // Rent leaves for the lord, the owners take their share, and the rest
        // is the workers'.
        let (rent, capital) = self.dues(s, w);
        // Where the tithe left as sheaves, this is the coin of the rest.
        let carted = self.tithe_in_kind(s, w).map_or(0.0, |t| t.1);
        let coin = if carted > 0.0 { coin / (1.0 - carted) } else { coin };
        if let Some(l) = self.landlord(s).filter(|_| rent > 0.0) {
            self.lords[l].purse += coin * rent;
        }
        // The tithe leaves too, for the lord's seat.
        let tithe = self.tithe_from(s, w);
        if let Some((seat, share)) = tithe.filter(|_| carted <= 0.0) {
            self.settlements[seat].household_cash += coin * share;
        }
        let gone = rent + tithe.map_or(0.0, |t| t.1);
        let owned = coin * capital;
        let worked = coin * (1.0 - gone - capital).max(0.0);
        let own = worked * (1.0 - self.config.labour.shared_income);
        let coin = owned + worked;
        self.settlements[s].household_cash += coin;
        // Farm people who did part of the work in winter have that part of the pay.
        let lent = own * self.settlements[s].sites[w].lent;
        let fields: Vec<usize> = if lent > 0.0 { (0..self.settlements[s].sites.len()).filter(|&k| self.in_fields(s, k)).collect() } else { Vec::new() };
        let folk: f64 = fields.iter().map(|&k| self.settlements[s].groups[k].people).sum();
        let own = if folk > 0.0 { own - lent } else { own };
        for k in fields.into_iter().filter(|_| folk > 0.0) {
            let group = &mut self.settlements[s].groups[k];
            let part = lent * group.people / folk;
            group.purse += part;
            group.takings += part;
        }
        let group = &mut self.settlements[s].groups[w];
        group.purse += own;
        group.takings += own;
        let land = !self.config.recipes[self.settlements[s].sites[w].recipe].land.is_empty();
        let owned = if land { owned - self.rent_to_capital(s, owned) } else { owned };
        let owned = owned - self.pay_backers(s, w, owned);
        self.to_owners(s, owned, if land { crate::From::Land } else { crate::From::Works });
    }

    /// Notes what each trade took home today.
    pub(crate) fn reckon(&mut self, s: usize) {
        for group in &mut self.settlements[s].groups {
            let today = std::mem::take(&mut group.takings) / group.people.max(1.0);
            group.earns += (today - group.earns) / 30.0;
        }
        if let Some((i, _)) = self.dealers() {
            let dealt = std::mem::take(&mut self.settlements[s].dealt);
            let fee = self.service_fee(s, i);
            let wanted = if fee > 0.0 { dealt / fee } else { 0.0 };
            self.note_service(s, i, wanted, self.service_room(s, i));
        }
    }

    /// Divides a new town's people by what it needs made, and its coin by head.
    pub(crate) fn staff(&mut self, s: usize) {
        let population = f64::from(self.settlements[s].population);
        let wanted: Vec<f64> = self
            .config
            .services
            .iter()
            .map(|x| {
                let households: f64 = self.config.tiers.iter().zip(&x.by_tier).map(|(t, &n)| population * t.share * n).sum();
                households
                    + x.houses.as_ref().map_or(0.0, |h| self.settlements[s].houses * h.upkeep)
                    + x.post.as_ref().map_or(0.0, |p| population * p.per_head)
            })
            .collect();
        let mut need: Vec<f64> = self.settlements[s]
            .sites
            .iter()
            .map(|site| {
                let output = self.config.recipes[site.recipe].output_id;
                let wanted = site.capacity.min(self.settlements[s].daily[output]);
                wanted / self.per_worker(s, site.recipe).max(1e-9) + 1.0
            })
            .collect();
        need.extend(wanted.iter().zip(&self.config.services).map(|(n, x)| n / x.per_worker));
        let total: f64 = need.iter().sum();
        let owners = self.owner_share();
        let owned = self.config.ownership.is_some();
        let town = &mut self.settlements[s];
        town.served = vec![0.0; wanted.len()];
        town.service_wanted = wanted;
        town.groups = need
            .into_iter()
            .map(|n| Group { people: population * (1.0 - owners) * n / total, fed: 1.0, ..Group::default() })
            .collect();
        if owned {
            town.groups.push(Group { people: population * owners, fed: 1.0, ..Group::default() });
        }
        // Everyone starts with the same coin, owners included.
        let each = town.household_cash / population.max(1.0);
        town.groups.iter_mut().for_each(|g| g.purse = each * g.people);
        self.settle(s);
    }

    /// What one more worker of a trade could expect to take home, a head of
    /// their household a day: the same measure as `Group::earns`.
    pub(crate) fn prospect(&self, s: usize, w: usize) -> f64 {
        self.prospect_with(s, w, self.tech_factor(s, w))
    }

    /// The same, were the workshop to make this many times what bare hands do.
    pub(crate) fn prospect_with(&self, s: usize, w: usize, tech: f64) -> f64 {
        let site = &self.settlements[s].sites[w];
        let recipe = &self.config.recipes[site.recipe];
        let output = recipe.output_id;
        let price = self.price(s, output) + self.byproduct_worth(s, site.recipe);
        // Nothing for one more where there is no room, or nothing to work on.
        if self.workers(s, w) >= self.places(s, w) || !self.can_supply(s, site.recipe, 1.0) {
            return 0.0;
        }
        let cost = self.input_cost(s, site.recipe);
        if !self.worth_making(s, output, price, cost) {
            return 0.0;
        }
        let made = self.per_worker(s, site.recipe) * self.yield_factor(s, site.recipe) * self.kit_factor(s, w) * tech;
        let (rent, capital) = self.dues(s, w);
        // What a worker can expect is what is left once the tithe has gone.
        let tithe = self.tithe_from(s, w).map_or(0.0, |t| t.1);
        let own = (1.0 - rent - tithe - capital).max(0.0) * (1.0 - self.config.labour.shared_income);
        let (paid, spent) = self.at_the_stall(s, price, cost);
        // Growers of food eat of it before they share or sell, and need not buy that.
        let food = self.config.goods[output].food;
        let table = if food > 0.0 { (made * self.config.market.own_food).min(self.config.goods[output].own_share / (food * self.at_work_share())) } else { 0.0 };
        ((paid - spent).max(0.0) * (made - table) * own + (price - cost).max(0.0) * table) * self.at_work_share()
    }

    pub(crate) fn change_trades(&mut self, s: usize) {
        self.change_goods_trades(s);
        self.fill_services(s);
    }

    /// Those who serve take up or give up the work as it is wanted. Hands come
    /// first from those with no room to work in their own trade, then from
    /// those who earn less than service pays.
    fn fill_services(&mut self, s: usize) {
        let sites = self.settlements[s].sites.len();
        let (share, workforce) = (self.config.labour.change_share, self.at_work_share());
        for i in 0..self.config.services.len() {
            let per_worker = self.config.services[i].per_worker;
            let goal = self.settlements[s].service_wanted[i] / per_worker / workforce;
            let gap = (goal - self.settlements[s].groups[sites + i].people) * share;
            if gap < 0.0 {
                let mut room: Vec<f64> = (0..sites).map(|w| self.places(s, w)).collect();
                if self.config.labour.leavers_to_vacancies {
                    let free: Vec<f64> = room.iter().enumerate().map(|(w, all)| (all - self.workers(s, w)).max(0.0)).collect();
                    // Where every workshop is full they crowd in as they can.
                    if free.iter().sum::<f64>() > 0.0 {
                        room = free;
                    }
                }
                let total: f64 = room.iter().sum();
                if total > 0.0 {
                    let part: Vec<f64> = room.iter().map(|r| r / total).collect();
                    let groups = &mut self.settlements[s].groups;
                    let (n, coin) = take_from(&mut groups[sites + i], -gap);
                    let hungry = groups[sites + i].hungry;
                    for (group, p) in groups.iter_mut().zip(part) {
                        group.join(n * p, hungry);
                        group.people += n * p;
                        group.purse += coin * p;
                    }
                }
                continue;
            }
            // Once the trade has people, what it has really paid them counts if
            // that is less than what a busy day would pay.
            let full = per_worker * self.service_fee(s, i) * (1.0 - self.config.labour.shared_income) * workforce;
            let group = &self.settlements[s].groups[sites + i];
            let pay = if group.people >= 1.0 { full.min(group.earns) } else { full };
            let idle: Vec<f64> = (0..sites)
                .map(|w| (self.settlements[s].groups[w].people - self.places(s, w) / workforce).max(0.0))
                .collect();
            let poor: Vec<f64> = (0..sites)
                .map(|w| {
                    let g = &self.settlements[s].groups[w];
                    if g.earns < pay { (g.people - idle[w]) * share } else { 0.0 }
                })
                .collect();
            let (all_idle, all_poor): (f64, f64) = (idle.iter().sum(), poor.iter().sum());
            let from_idle = (gap / all_idle.max(1e-9)).min(1.0);
            let from_poor = ((gap - all_idle * from_idle).max(0.0) / all_poor.max(1e-9)).min(1.0);
            let groups = &mut self.settlements[s].groups;
            for w in 0..sites {
                let (n, coin) = take_from(&mut groups[w], idle[w] * from_idle + poor[w] * from_poor);
                let hungry = groups[w].hungry;
                groups[sites + i].join(n, hungry);
                groups[sites + i].people += n;
                groups[sites + i].purse += coin;
            }
        }
    }

    /// What people who work for others take home here, on average.
    pub(crate) fn run_of_pay(&self, s: usize) -> f64 {
        let groups = &self.settlements[s].groups;
        let workers = self.owners(s).unwrap_or(groups.len());
        groups[..workers].iter().map(|g| g.earns * g.people).sum::<f64>() / (if self.config.moving.is_some() {
            // Newcomers are no owners, so those are counted and not supposed.
            groups[..workers].iter().map(|g| g.people).sum::<f64>().max(1e-9)
        } else {
            f64::from(self.settlements[s].population) * (1.0 - self.owner_share())
        })
    }

    /// Some leave poorly paid work for trades that make goods and have room.
    fn change_goods_trades(&mut self, s: usize) {
        let population = f64::from(self.settlements[s].population);
        if population <= 0.0 {
            return;
        }
        let trades = self.settlements[s].sites.len();
        // What people have been taking home, against what each trade could
        // pay one more.
        let groups = &self.settlements[s].groups;
        let value: Vec<f64> = groups.iter().map(|g| g.earns).collect();
        let workers = self.owners(s).unwrap_or(groups.len());
        let mean = self.run_of_pay(s);
        let drawn = |over: f64| -> Vec<f64> {
            (0..trades)
                .map(|w| (self.prospect(s, w) - over).max(0.0) * (self.places(s, w) - self.workers(s, w)).max(0.0))
                .collect()
        };
        if mean <= 0.0 {
            return;
        }
        let (mut draw, mut floor) = (drawn(mean), mean);
        if draw.iter().sum::<f64>() <= 0.0 {
            // Nothing with room pays above the run of things. Those who earn
            // next to nothing still take whatever pays better than that.
            floor = mean * self.config.labour.starved_share;
            draw = drawn(floor);
        }
        let pull: f64 = draw.iter().sum();
        if pull <= 0.0 {
            return;
        }
        let share = self.config.labour.change_share;
        let intake = self.config.labour.craft_intake;
        let town = &self.settlements[s];
        let leaving: Vec<f64> = value.iter().take(workers).map(|&v| share * ((floor - v) / floor.max(1e-9)).clamp(0.0, 1.0)).collect();
        let people: f64 = town.groups.iter().zip(&leaving).map(|(g, l)| g.people * l).sum();
        if people <= 0.0 {
            return;
        }
        // Crafts, which need no land, take only so many learners at a time.
        let taken: Vec<f64> = (0..trades)
            .map(|w| {
                let want = people * draw[w] / pull;
                let craft = self.config.recipes[town.sites[w].recipe].land.is_empty();
                if intake > 0.0 && craft { want.min(intake * town.groups[w].people.max(1.0)) } else { want }
            })
            .collect();
        // Those turned away stay where they are.
        let part = taken.iter().sum::<f64>() / people;
        let town = &mut self.settlements[s];
        let (mut moved, mut purse, mut hungry) = (0.0, 0.0, 0.0);
        for (group, &l) in town.groups.iter_mut().zip(&leaving) {
            let (n, coin) = (group.people * l * part, group.purse * l * part);
            group.people -= n;
            group.purse -= coin;
            moved += n;
            purse += coin;
            hungry += n * group.hungry;
        }
        for (group, &n) in town.groups.iter_mut().zip(&taken) {
            group.join(n, hungry / moved.max(1e-9));
            group.people += n;
            group.purse += purse * n / moved.max(1e-9);
        }
    }
}

/// Takes up to `n` people and their share of the purse out of a group.
fn take_from(group: &mut Group, n: f64) -> (f64, f64) {
    let n = n.clamp(0.0, group.people);
    let coin = group.purse * n / group.people.max(1e-9);
    group.people -= n;
    group.purse -= coin;
    (n, coin)
}

#[cfg(test)]
mod crowded_crafts {
    use super::*;
    use crate::config::Config;

    fn town(change: impl Fn(&mut Config)) -> (World, usize) {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        change(&mut c);
        let w = World::new(c);
        let s = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).max_by_key(|&s| w.settlements[s].population).unwrap();
        (w, s)
    }

    #[test]
    fn food_for_ones_own_table_draws_people_to_the_land() {
        let farm = |own_food: f64| {
            let (w, s) = town(|c| c.market.own_food = own_food);
            let farm = w.settlements[s].sites.iter().position(|x| w.config.recipes[x.recipe].output == "grain").unwrap();
            let weaver = w.settlements[s].sites.iter().position(|x| w.config.recipes[x.recipe].output == "cloth").unwrap();
            let mut w = w;
            (w.settlements[s].groups[farm].people, w.settlements[s].groups[weaver].people) = (1.0, 1.0);
            (w.prospect(s, farm), w.prospect(s, weaver))
        };
        let (none, some) = (farm(0.0), farm(0.75));
        assert!(none.0 > 0.0 && some.0 > none.0, "{none:?} {some:?}");
        assert_eq!(none.1, some.1);
    }

    #[test]
    fn a_grower_lives_on_its_own_food_only_so_far() {
        let kept = |own_share: f64| {
            let (mut w, _) = town(|c| {
                c.market.own_food = 0.75;
                let fish = c.goods.iter().position(|g| g.name == "fresh fish").unwrap();
                c.goods[fish].own_share = own_share;
            });
            (0..30).for_each(|_| w.step());
            let waters = w.config.recipes.iter().position(|r| r.name == "fishery").unwrap();
            let t = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).find_map(|s| {
                let i = w.settlements[s].sites.iter().position(|x| x.recipe == waters && x.made > 1.0)?;
                Some((s, i))
            });
            let (s, i) = t.expect("a town that fishes");
            w.work(s);
            let owners = w.owners(s).map_or(0.0, |k| w.settlements[s].groups[k].kept.1);
            let g = &w.settlements[s].groups[i];
            (g.kept.1 * w.config.goods[g.kept.0].food / g.people, owners)
        };
        let (all, some) = (kept(1.0), kept(0.17));
        assert!(all.0 > 0.5 && (some.0 - 0.17).abs() < 1e-6, "{all:?} {some:?}");
    }

    /// How many join a workshop with no free place when servants are let go.
    fn joined_a_full_shop(to_vacancies: bool) -> f64 {
        let (mut w, s) = town(|c| c.labour.leavers_to_vacancies = to_vacancies);
        let sites = w.settlements[s].sites.len();
        w.settlements[s].groups[0].people = 2.0 * w.places(s, 0) / w.at_work_share();
        w.settlements[s].groups[1].people = 0.0;
        for i in 0..w.config.services.len() {
            w.settlements[s].groups[sites + i].people = 50.0;
            w.settlements[s].service_wanted[i] = 0.0;
        }
        let before = w.settlements[s].groups[0].people;
        w.fill_services(s);
        w.settlements[s].groups[0].people - before
    }

    #[test]
    fn those_let_go_do_not_crowd_into_a_full_shop() {
        assert!(joined_a_full_shop(false) > 0.1);
        assert!(joined_a_full_shop(true).abs() < 1e-9);
    }

    #[test]
    fn a_shop_stops_when_what_it_is_really_paid_does_not_cover_inputs() {
        for real in [false, true] {
            let (mut w, s) = town(|c| {
                c.market.true_craft_margin = real;
                c.market.crafts_stop_on_cost = true;
            });
            // The market owes a fifth of all it may.
            let limit = w.config.market.credit_floats.unwrap() * w.config.market.market_coin_per_head * f64::from(w.settlements[s].population);
            w.settlements[s].market_cash = -0.2 * limit;
            let bread = w.config.good_index("bread").unwrap();
            assert_eq!(w.worth_making(s, bread, 10.0, 8.0), !real);
            assert!(w.worth_making(s, bread, 20.0, 8.0));
        }
    }

    #[test]
    fn dealers_share_what_trade_gains_and_nothing_else() {
        let layer = include_str!("../../../trials/britain/zl_dealers.toml");
        let mut c = Config::parse_layers(include_str!("../../../packs/northern_1400.toml"), &[layer]).unwrap();
        c.labour.settle_days = 0;
        let mut w = World::new(c);
        let (s, i) = (0, w.dealers().unwrap().0);
        let (k, o) = (w.settlements[s].sites.len() + i, w.owners(s).unwrap());
        w.settlements[s].groups[k].people = 5.0;
        let before = [w.settlements[s].groups[k].purse, w.settlements[s].groups[o].purse];
        w.to_owners(s, 100.0, crate::From::Land);
        w.to_owners(s, 100.0, crate::From::Carriers);
        let got = [w.settlements[s].groups[k].purse - before[0], w.settlements[s].groups[o].purse - before[1]];
        // The part of it that goes round the town is shared out with the rest.
        let own = 1.0 - w.config.labour.shared_income;
        assert!((got[0] - 42.0 * own).abs() < 1e-6 && (got[1] - 158.0).abs() < 1e-6, "{got:?}");
        // And as they earn, more take it up.
        let wanted = w.settlements[s].service_wanted[i];
        w.settlements[s].groups.iter_mut().for_each(|g| g.earns = 1.0);
        w.reckon(s);
        assert!(w.settlements[s].service_wanted[i] > wanted);
    }

    #[test]
    fn part_of_the_rents_is_spent_in_the_capital_and_no_coin_is_made() {
        let layer = include_str!("../../../trials/britain/zq_rents_in_london.toml");
        let mut c = Config::parse_layers(include_str!("../../../packs/northern_1400.toml"), &[layer]).unwrap();
        c.labour.settle_days = 0;
        let mut w = World::new(c);
        let seat = w.lords[0].seat;
        let s = (0..w.settlements.len()).find(|&s| s != seat && w.settlements[s].outside.is_none() && w.settlements[s].household_cash > 100.0).unwrap();
        let o = w.owners(seat).unwrap();
        let (all, purse) = (w.total_money(), w.settlements[seat].groups[o].purse);
        assert!((w.rent_to_capital(s, 100.0) - 19.0).abs() < 1e-9);
        assert!((w.settlements[seat].groups[o].purse - purse - 19.0).abs() < 1e-9 && (w.total_money() - all).abs() < 1e-6);
        // What is earned there stays there.
        assert_eq!(w.rent_to_capital(seat, 100.0), 0.0);
    }
}
