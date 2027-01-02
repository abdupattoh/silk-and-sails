//! Taxes and lords. Coin households do not need is taxed at three levels. A
//! town's rate pays its own public posts; its lord takes a levy; the realm's
//! takings return as relief to hungry towns, pay its debt and offices in the
//! capital, or else go to the lords, who buy
//! luxuries where they sit and keep a household there. No coin appears or
//! vanishes.

use serde::{Deserialize, Serialize};
use crate::books::Holder;
use crate::config::by_line;
use crate::stock_days;
use crate::{daily_use, World};

/// A lord with a purse, seated in one town.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Lord {
    pub seat: usize,
    pub purse: f64,
    /// The good in fashion with them.
    pub favourite: usize,
    /// How much of a full set of patrols they paid for yesterday.
    pub patrols: f64,
}

impl World {
    /// Lords sit in the largest towns, one each.
    pub(crate) fn seat_lords(&mut self) {
        let mut towns: Vec<usize> = (0..self.settlements.len()).filter(|&s| self.settlements[s].outside.is_none()).collect();
        towns.sort_by_key(|&s| std::cmp::Reverse(self.settlements[s].population));
        let lords: Vec<Lord> = towns
            .into_iter()
            .take(self.config.elite.lords)
            .map(|seat| Lord { seat, purse: 0.0, favourite: self.fancy(), patrols: 0.0 })
            .collect();
        self.lords = lords;
        for s in 0..self.settlements.len() {
            if self.settlements[s].outside.is_some() {
                continue;
            }
            self.retarget(s);
            self.settlements[s].stock = self.settlements[s].target.clone();
            // Nobody starts with more than their stores hold.
            for g in 0..self.config.goods.len() {
                let over = self.stored(s, self.store_of(g)) - self.settlements[s].space[self.store_of(g)];
                if over > 0.0 {
                    let cut = (over / self.config.goods[g].bulk).min(self.settlements[s].stock[g]);
                    self.settlements[s].stock[g] -= cut;
                }
            }
        }
    }

    /// A good a lord might take a liking to.
    fn fancy(&mut self) -> usize {
        let wants: Vec<usize> = self
            .config
            .elite
            .goods
            .keys()
            .filter_map(|name| self.config.good_index(name))
            .collect();
        if wants.is_empty() {
            0
        } else {
            wants[self.rng.below(wants.len())]
        }
    }

    /// How much a lord wants of a good in a day.
    fn craving(&self, lord: &Lord, g: usize) -> f64 {
        let each = self.config.elite.goods.get(&self.config.goods[g].name).copied().unwrap_or(0.0);
        if g == lord.favourite {
            each * self.config.elite.favourite_times
        } else {
            each
        }
    }

    /// Where a workshop's usual input is short, the town wants what stands in
    /// for it too, in step with the shortfall.
    fn demand_stand_ins(&self, s: usize, works: &[(usize, f64)], demand: &mut [f64]) {
        let town = &self.settlements[s];
        for &(r, capacity) in works {
            let recipe = &self.config.recipes[r];
            for (&(g, need), stand_in) in recipe.input_ids.iter().zip(&recipe.substitute_ids) {
                let Some((other, rate)) = *stand_in else { continue };
                let aim = town.target.get(g).copied().unwrap_or(0.0).max(1.0);
                let held = town.stock.get(g).copied().unwrap_or(0.0);
                // What is made in the town comes in daily, and needs less by.
                let covered = if works.iter().any(|w| self.config.recipes[w.0].output_id == g) {
                    (held / (aim * 0.5)).clamp(0.25, 1.0)
                } else {
                    (held / aim).clamp(0.0, 1.0)
                };
                demand[other] += capacity * need * rate * (1.0 - covered);
            }
        }
    }

    /// The stock a town's market aims for, lords' demand included, and which
    /// goods it has any use for.
    pub(crate) fn retarget(&mut self, s: usize) {
        if self.settlements[s].outside.is_some() {
            return;
        }
        let town = &self.settlements[s];
        let works: Vec<(usize, f64)> = town
            .sites
            .iter()
            .enumerate()
            .map(|(w, site)| {
                let could = site.capacity * self.tech_factor(s, w);
                // A quarter at least, or an idle shop would never be supplied.
                let market = &self.config.market;
                if !market.demand_as_worked {
                    return (site.recipe, could);
                }
                // Looms with weavers standing by call for yarn, though none
                // came yesterday.
                let ready = if market.stock_for_hands && w < town.groups.len() {
                    (self.per_worker(s, site.recipe) * self.workers(s, w) * self.tech_factor(s, w)).min(could)
                } else {
                    0.0
                };
                (site.recipe, site.made.max(ready).clamp(could * 0.25, could.max(0.0)))
            })
            .collect();
        let mut demand = daily_use(&self.config, town.population, town.houses, &works, &town.taste);
        if self.config.market.stock_for_buyers {
            // What growers eat of their own is not looked for at the stall.
            let all = daily_use(&self.config, town.population, town.houses, &[], &town.taste);
            for (g, daily) in demand.iter_mut().enumerate().filter(|&(g, _)| self.config.goods[g].food > 0.0) {
                *daily -= all[g] * town.at_home;
            }
        }
        if self.config.market.demand_substitutes {
            self.demand_stand_ins(s, &works, &mut demand);
        }
        for lord in self.lords.iter().filter(|l| l.seat == s) {
            for (g, daily) in demand.iter_mut().enumerate() {
                *daily += self.craving(lord, g);
            }
        }
        for (g, daily) in demand.iter_mut().enumerate() {
            *daily += self.wear_a_day(s, g);
        }
        // Goods wanted over the sea are wanted on the quay.
        let share = self.config.market.export_demand;
        if share > 0.0 && town.harbour {
            let harbours = self.settlements.iter().filter(|t| t.outside.is_none() && t.harbour && t.population > 0).count().max(1) as f64;
            for market in &self.config.outside {
                // What nobody here can make is not looked for from us.
                let ours = |name: &String| self.config.recipes.iter().any(|r| r.output == *name || r.byproducts.contains_key(name));
                for (name, offer) in market.goods.iter().filter(|(name, o)| o.price_in(self.year()) >= 1.0 && ours(name)) {
                    if let Some(g) = self.config.good_index(name) {
                        demand[g] += share * offer.a_day(self.year(), 1.0) / harbours;
                    }
                }
            }
        }
        // And what the work being built will take.
        if let Some(work) = self.next_work(s).map(|w| &self.config.works[w]) {
            let people = f64::from(self.settlements[s].population);
            for (name, &n) in &work.materials {
                if let Some(g) = self.config.good_index(name) {
                    demand[g] += n * people / work.days;
                }
            }
        }
        let mut abroad_only = Vec::new();
        if self.config.market.offtake_days > 0.0 {
            abroad_only = demand.iter().map(|&d| d <= 0.0).collect();
            for (daily, taken) in demand.iter_mut().zip(&self.settlements[s].offtake) {
                // Only where the town has no use of its own: added to what
                // it eats, sales away would have it hoard against itself.
                if *daily <= 0.0 {
                    *daily = *taken;
                }
            }
        }
        self.settlements[s].abroad_only = abroad_only;
        for (g, daily) in demand.into_iter().enumerate() {
            let mut days = self.days_held(s, g);
            if self.config.market.hold_winter_store {
                days = days.max(self.config.stores[self.store_of(g)].keep_days);
            }
            // Room on the quay for the cargo gathering there.
            let cargo = if self.exports(s) && !self.quay_prices() { self.export_cargo(g) } else { 0.0 };
            let made = works.iter().any(|&(r, capacity)| {
                let r = &self.config.recipes[r];
                capacity > 0.0 && (r.output == self.config.goods[g].name || r.byproducts.contains_key(&self.config.goods[g].name))
            });
            // A month of its own making, where that is for the ships, and what a
            // port gathers for them.
            let fetches = if self.config.market.makers_sell_abroad && (made || self.exports(s)) && daily <= 0.0 { self.fetches_abroad(s, g) } else { 0.0 };
            let for_ships = if fetches > 0.0 {
                let output = |r: usize| self.config.recipes[r].output_id == g;
                self.settlements[s].sites.iter().filter(|x| output(x.recipe)).map(|x| x.made).sum::<f64>() * stock_days(&self.config, g) + if self.exports(s) { self.export_cargo(g) } else { 0.0 }
            } else {
                0.0
            };
            let town = &mut self.settlements[s];
            if self.config.market.makers_sell_abroad {
                town.fetches.resize(self.config.goods.len(), 0.0);
                town.fetches[g] = fetches;
            }
            town.daily[g] = daily;
            town.used[g] = daily > 0.0;
            town.made_here[g] = made;
            town.target[g] = (daily * stock_days(&self.config, g)).max(self.config.market.min_stock).max(for_ships);
            town.held[g] = daily * (days - stock_days(&self.config, g)).max(0.0) + cargo;
        }
    }

    /// Each month, strikes coin for the people there are beyond those the world
    /// began with, so that prices do not fall without end as it fills. It goes
    /// to the lords, who spend it.
    pub(crate) fn mint(&mut self) {
        let Some(mint) = self.config.mint.clone() else { return };
        self.reckon_output();
        if !self.day.is_multiple_of(30) || self.first_people == 0 || self.lords.is_empty() {
            return;
        }
        let people: u32 = self.settlements.iter().map(|s| s.population).sum();
        // So many heads more, or so much more made as so many heads would.
        let heads = if mint.follow_output { f64::from(people).max(self.output_grown() * f64::from(self.first_people)) } else { f64::from(people) };
        let more = heads - f64::from(self.first_people);
        let per_head = (self.total_money() - self.totals.minted) / f64::from(self.first_people);
        let coin = (per_head * more - self.totals.minted) * mint.pace;
        if coin <= 0.0 {
            return;
        }
        let round = if people > 0 { coin * mint.to_households } else { 0.0 };
        if round > 0.0 {
            for s in 0..self.settlements.len() {
                let town = &mut self.settlements[s];
                town.household_cash += round * f64::from(town.population) / f64::from(people);
                self.settle(s);
            }
        }
        let each = (coin - round) / self.lords.len() as f64;
        for lord in &mut self.lords {
            lord.purse += each;
        }
        self.totals.minted += coin;
    }

    /// All made here so far at usual prices, less what was worked up into other
    /// goods or rotted. Houses, works and tools count, as what they are made of.
    pub(crate) fn output_so_far(&self) -> f64 {
        let t = &self.totals;
        self.config.goods.iter().enumerate().map(|(g, good)| good.base_price * (t.made[g] - t.made_abroad[g] - t.worked_up[g] - t.spoiled[g])).sum()
    }

    /// Takes stock of what the world made, once a year.
    fn reckon_output(&mut self) {
        let year = self.config.seasons.year_days.max(1);
        if self.day < self.output.since + year {
            return;
        }
        let now = self.output_so_far();
        let made = now - self.output.before;
        if self.output.first <= 0.0 {
            self.output.first = made;
            self.output.lately = made;
        } else {
            self.output.lately += (made - self.output.lately) * 0.2;
        }
        self.output.before = now;
        self.output.since = self.day;
    }

    /// What the world makes lately, in times its first year.
    pub fn output_grown(&self) -> f64 {
        if self.output.first > 0.0 { self.output.lately / self.output.first } else { 1.0 }
    }

    /// One day of collecting and spending.
    pub(crate) fn rule(&mut self) {
        let tax = self.config.tax.clone();
        let mut realm = 0.0;
        for s in 0..self.settlements.len() {
            // Nobody here rules over the markets beyond the sea.
            if self.settlements[s].outside.is_some() {
                continue;
            }
            self.settle(s);
            self.give_alms(s);
            realm += self.poll_and_return(s);
            self.settle(s);
            // An army takes what it finds in the town's chest.
            if let Some(l) = self.landlord(s).filter(|_| !self.troubles.is_empty()) {
                let seized = self.settlements[s].treasury.max(0.0) * self.chest_levy(s).min(1.0);
                self.hand(Holder::Chest(s), Holder::Lord(l), seized);
            }
            // Each trade is taxed on what it holds beyond its needs.
            let spare: Vec<f64> = self.settlements[s]
                .groups
                .iter()
                .map(|g| (g.purse - tax.free_per_head * g.people).max(0.0))
                .collect();
            let all: f64 = spare.iter().sum();
            if all <= 0.0 {
                continue;
            }
            // A town asks only for what its posts still need.
            let wanted = (self.posts_bill(s) + self.works_bill(s) - self.settlements[s].treasury).max(0.0);
            let lord = self.landlord(s);
            let mut levies = [
                (all * tax.town_rate).min(wanted),
                if lord.is_some() { all * (tax.lord_rate + self.war_levy(s)).min(0.5) } else { 0.0 },
                all * tax.realm_rate,
            ];
            // War on top of high rates may ask for more than there is.
            let asked: f64 = levies.iter().sum();
            if asked > all {
                levies.iter_mut().for_each(|x| *x *= all / asked);
            }
            let due = asked.min(all);
            let town = &mut self.settlements[s];
            for (group, spare) in town.groups.iter_mut().zip(spare) {
                group.purse -= due * spare / all;
            }
            town.household_cash -= due;
            town.tax_paid += due;
            town.levies.iter_mut().zip(levies).for_each(|(a, b)| *a += b);
            town.treasury += levies[0];
            if let Some(l) = lord {
                self.lords[l].purse += levies[1];
            }
            realm += levies[2];
        }
        self.treasury += realm;
        self.relieve(realm * tax.relief_share);
        self.pay_capital(realm);
        self.fund_posts();
        self.build_works();
        // The rest of the day's takings, and anything left over, to the lords.
        if !self.lords.is_empty() {
            let each = self.treasury / self.lords.len() as f64;
            for l in 0..self.lords.len() {
                self.hand(Holder::Realm, Holder::Lord(l), each);
            }
        }

        let elite = self.config.elite.clone();
        if self.day.is_multiple_of(elite.fashion_days) {
            for l in 0..self.lords.len() {
                self.lords[l].favourite = self.fancy();
                self.retarget(self.lords[l].seat);
            }
        }
        for l in 0..self.lords.len() {
            let seat = self.lords[l].seat;
            // Servants, bailiffs and retainers are paid across the lord's
            // lands, but for those of the household itself, at the seat.
            let mut wages = self.lords[l].purse * elite.household_share;
            self.lords[l].purse -= wages;
            if elite.at_seat > 0.0 {
                let here = wages * elite.at_seat;
                self.settlements[seat].household_cash += here;
                wages -= here;
            }
            // Nobody patrols, or serves, where nobody lives.
            let held: Vec<usize> = (0..self.settlements.len()).filter(|&t| self.settlements[t].population > 0 && self.landlord(t) == Some(l)).collect();
            // Patrols on the lord's lands, whose pay is spent there.
            let bill = elite.patrol_cost * held.len() as f64;
            let paid = bill.min(self.lords[l].purse * elite.patrol_share).max(0.0);
            self.lords[l].patrols = if bill > 0.0 { paid / bill } else { 0.0 };
            if paid > 0.0 {
                self.lords[l].purse -= paid;
                for &t in &held {
                    self.settlements[t].household_cash += paid / held.len() as f64;
                }
            }
            let people: f64 = held.iter().map(|&t| f64::from(self.settlements[t].population)).sum();
            if people > 0.0 {
                for &t in &held {
                    self.settlements[t].household_cash += wages * f64::from(self.settlements[t].population) / people;
                }
            } else {
                self.settlements[seat].household_cash += wages;
            }
            for g in 0..self.config.goods.len() {
                let want = self.craving(&self.lords[l], g);
                if want > 0.0 && !(self.config.goods[g].meat && self.is_lent()) {
                    let (got, _) = self.buy(Holder::Lord(l), seat, g, want, self.lords[l].purse);
                    self.totals.eaten[g] += got;
                    self.totals.lordly[g] += got;
                }
            }
        }
    }

    /// Out of what the realm took today, interest to the owners of its capital
    /// and pay for its court and offices there, as far as its purse goes.
    fn pay_capital(&mut self, taken: f64) {
        let (Some(crown), Some(seat)) = (&self.config.crown, self.lords.first().map(|l| l.seat)) else { return };
        let year = self.year();
        let share = |dated: &[(i64, f64)]| by_line(dated, year).unwrap_or(0.0);
        let (interest, offices) = (taken * share(&crown.interest), taken * share(&crown.offices));
        let purse = self.treasury.max(0.0);
        // Nobody is paid where nobody lives. Who lent is paid first.
        if self.settlements[seat].population == 0 {
            return;
        }
        let interest = interest.min(purse);
        let offices = offices.min(purse - interest);
        self.hand(Holder::Realm, Holder::Households(seat), interest + offices);
        self.to_owners(seat, interest, crate::From::Interest);
    }

    /// The owners give to those with next to nothing.
    fn give_alms(&mut self, s: usize) {
        let (share, below) = (self.config.people.alms, self.config.people.alms_below);
        let free = self.config.tax.free_per_head;
        let Some(k) = self.owners(s).filter(|_| share > 0.0) else { return };
        let meals = self.config.people.alms_meals;
        let below = if meals > 0.0 { meals * self.cheapest_meal(s) } else { below };
        let town = &mut self.settlements[s];
        let short: Vec<f64> = town.groups.iter().map(|g| (below * g.people - g.purse).max(0.0)).collect();
        let all: f64 = short.iter().sum();
        let spare = (town.groups[k].purse - free * town.groups[k].people).max(0.0);
        let gift = (spare * share).min(all);
        if gift <= 0.0 {
            return;
        }
        town.groups[k].purse -= gift;
        for (group, short) in town.groups.iter_mut().zip(short) {
            group.purse += gift * short / all;
        }
    }

    /// The poll tax, and whatever a town's purse holds beyond a month of what
    /// it has to pay, which goes back to its people.
    fn poll_and_return(&mut self, s: usize) -> f64 {
        let poll = self.config.tax.poll;
        let keep = (self.posts_bill(s) + self.works_bill(s)) * 30.0;
        let over = (self.settlements[s].treasury - keep).max(0.0);
        self.hand(Holder::Chest(s), Holder::Households(s), over);
        let town = &mut self.settlements[s];
        let mut taken = 0.0;
        for group in &mut town.groups {
            let owed = (poll * group.people).min(group.purse.max(0.0));
            group.purse -= owed;
            taken += owed;
        }
        town.household_cash -= taken;
        town.tax_paid += taken;
        town.levies[2] += taken;
        taken
    }

    /// Shares `amount` among hungry towns, by how many mouths go unfed.
    fn relieve(&mut self, amount: f64) {
        let content = self.config.people.content;
        let by_group = self.config.tax.relief_by_group;
        let owners: Vec<Option<usize>> = (0..self.settlements.len()).map(|s| self.owners(s)).collect();
        // What each working group of a town weighs in the sharing.
        let weights: Vec<Vec<f64>> = self
            .settlements
            .iter()
            .zip(&owners)
            .map(|(town, &owners)| {
                town.groups
                    .iter()
                    .enumerate()
                    .map(|(k, g)| match () {
                        _ if Some(k) == owners => 0.0,
                        _ if by_group => g.people * (content - g.fed).max(0.0),
                        _ => g.people,
                    })
                    .collect()
            })
            .collect();
        let need: Vec<f64> = self
            .settlements
            .iter()
            .zip(&weights)
            .map(|(s, weights)| match () {
                _ if by_group => weights.iter().sum(),
                _ if s.comfort < content => f64::from(s.population) * (content - s.comfort),
                _ => 0.0,
            })
            .collect();
        let total: f64 = need.iter().sum();
        if total <= 0.0 {
            return;
        }
        for (s, (share, weights)) in need.into_iter().zip(weights).enumerate() {
            let dole = amount * share / total;
            self.hand(Holder::Realm, Holder::Households(s), dole);
            let town = &mut self.settlements[s];
            town.relief_got += dole;
            // Relief is for working households, not the owners.
            let all: f64 = weights.iter().sum();
            for (group, weight) in town.groups.iter_mut().zip(weights) {
                if all > 0.0 {
                    group.purse += dole * weight / all;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Crown;
    use crate::{Config, World};

    #[test]
    fn the_crown_pays_in_its_capital_and_makes_no_coin() {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        c.crown = Some(Crown { interest: vec![(1300, 0.0), (1500, 0.5)], offices: vec![(1400, 0.5)] });
        let mut w = World::new(c);
        let (seat, year) = (w.lords[0].seat, w.year());
        assert_eq!(year, 1400);
        w.treasury = 100.0;
        let (before, held) = (w.total_money(), w.settlements[seat].household_cash);
        w.pay_capital(80.0);
        // A quarter as interest and half for the offices.
        assert!((w.settlements[seat].household_cash - held - 60.0).abs() < 1e-9);
        assert!((w.treasury - 40.0).abs() < 1e-9 && (w.total_money() - before).abs() < 1e-6);
        // It pays no more than it has.
        w.pay_capital(1000.0);
        assert!(w.treasury.abs() < 1e-9);
    }
}
