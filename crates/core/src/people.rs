//! Births, deaths, moving and houses. Households move when a town they have
//! heard of has been feeding its people clearly better than their own, if they
//! can pay for the journey and a roof. No coin appears or vanishes: provisions
//! for the road are bought at home, and the rest goes with them.

use crate::books::Holder;
use crate::config::{by_line, within, People, Recipe};
use crate::{Settlement, Terrain, World};

impl Settlement {

    /// The share of a famine's deaths that falls on a town. Where deaths do not
    /// rise in step with hunger, each trade is weighed by its own: a tenth
    /// without food die, though the town as a whole is nine tenths fed.
    pub fn hunger(&self, p: &People) -> f64 {
        let held: f64 = self.groups.iter().map(|g| g.people).sum();
        if p.hunger_from == 0.0 || held <= 0.0 {
            return 1.0 - self.comfort;
        }
        // [ref: kasahara-li-2020, Table A.10, column 4]
        // Nobody in the study ate less than a third of their need; below a
        // hundredth the logarithm is held, so as to stay finite.
        let deadly = |missed: f64| ((1.0 - p.hunger_from) / (1.0 - missed).max(0.01)).ln().max(0.0);
        self.groups.iter().map(|g| g.people * deadly(g.hungry)).sum::<f64>() / held
    }
}

impl People {
    /// Births a year for each person in a town that is fed, by what a day's pay
    /// has bought there.
    fn births(&self, living: f64, year: i64) -> f64 {
        let line = &self.births_by_pay;
        let (Some(first), Some(last)) = (line.first(), line.last()) else { return self.births_per_year };
        if living <= 0.0 || !within(self.births_by_pay_years[0], self.births_by_pay_years[1], year) {
            return self.births_per_year;
        }
        let between = line.windows(2).find(|w| living >= w[0][0] && living < w[1][0]);
        let step = |w: &[[f64; 2]]| w[0][1] + (w[1][1] - w[0][1]) * (living - w[0][0]) / (w[1][0] - w[0][0]);
        between.map_or(if living < first[0] { first[1] } else { last[1] }, step)
    }
}

impl World {
    /// Those who live in the town itself: all but the households that work the
    /// land. Fishers live in it. With `[countryside]`, a place that did not open as
    /// a town is a district of villages, and its town is only those whose trades
    /// gather in one, with their part of the servants, builders and owners.
    pub fn townsfolk(&self, s: usize) -> f64 {
        let town = &self.settlements[s];
        let on_land = |r: &Recipe| r.land.keys().any(|t| !matches!(t, Terrain::Sea | Terrain::River));
        let trades = || town.sites.iter().zip(&town.groups).map(|(site, g)| (site, &self.config.recipes[site.recipe], g.people));
        let afield: f64 = trades().filter(|(_, r, _)| on_land(r)).map(|x| x.2).sum();
        let all = (f64::from(town.population) - afield).max(0.0);
        let Some(c) = self.config.countryside.as_ref().filter(|_| s >= self.config.map.towns_at_opening()) else { return all };
        let (mut out, mut within) = (afield, 0.0);
        for (site, recipe, people) in trades().filter(|(_, r, _)| !on_land(r)) {
            // Of a village trade, as much is in mills as its machines are built.
            let milled = || recipe.upgrades.iter().zip(&site.gear).filter(|(u, _)| c.mills.contains(&u.name)).map(|(_, &built)| built).fold(0.0, f64::max);
            let inside = if c.trades.contains(&recipe.name) { milled() } else { 1.0 };
            within += people * inside;
            out += people * (1.0 - inside);
        }
        f64::from(town.population) * within / (within + out).max(1e-9)
    }

    /// What a day's pay buys, in meals of the cheapest food, for each of those
    /// who work for their living in a town.
    fn pay_here(&self, s: usize) -> Option<f64> {
        let meal = self.cheapest_meal(s);
        let workers = self.settlements[s].groups.iter().enumerate().filter(|(k, _)| self.owners(s) != Some(*k));
        let (pay, people) = workers.fold((0.0, 0.0), |sum, (_, g)| (sum.0 + g.people * g.earns, sum.1 + g.people));
        (meal > 0.0 && people > 0.0).then(|| pay / people / meal)
    }

    /// One day of growth, decline and decay. Every few weeks, moves too.
    pub(crate) fn live(&mut self) {
        let p = self.config.people.clone();
        // A deserted town keeps the name it had; it is not a fed one.
        let sickness: Vec<f64> = (0..self.settlements.len()).map(|s| self.extra_deaths(s)).collect();
        let works = &self.config.works;
        let year = self.year();
        let inside: Vec<f64> = (0..self.settlements.len()).map(|s| self.townsfolk(s)).collect();
        let deadly_years = within(p.crowding_years[0], p.crowding_years[1], self.year());
        for ((town, sick), inside) in self.settlements.iter_mut().zip(sickness).zip(inside).filter(|((t, _), _)| t.population > 0) {
            // What clean water and the like spare in ordinary years.
            let spared: f64 = works.iter().zip(&town.works).filter(|(_, &done)| done >= 1.0).map(|(w, _)| 1.0 - w.base_deaths).product();
            town.comfort += (town.fed - town.comfort) / p.memory_days;
            let people = f64::from(town.population);
            let born = people * p.births(town.living, year) * town.comfort / 365.0;
            // What spares ordinary deaths spares the town air's too, and sewers
            // more of them.
            let cleaned: f64 = works.iter().zip(&town.works).filter(|(_, &done)| done >= 1.0).map(|(w, _)| 1.0 - w.crowding_deaths).product();
            let crowd = if p.crowding_from > 0 && deadly_years {
                // Those out on the farmsteads neither crowd it nor die of it.
                let from = f64::from(p.crowding_from);
                ((inside - from) / from).clamp(0.0, 2.0) * inside / people
            } else {
                0.0
            };
            let unhoused = (1.0 - town.houses * p.house_size / people.max(1.0)).clamp(0.0, 1.0);
            let air = (p.crowding_deaths * crowd * cleaned + p.unhoused_deaths * unhoused) * spared;
            for group in &mut town.groups {
                group.hungry += (1.0 - group.fed - group.hungry) / p.memory_days;
            }
            let hunger = town.hunger(&p);
            let rates = [p.hunger_deaths_per_year * hunger, sick + air, p.deaths_per_year * spared];
            let all: f64 = rates.iter().sum();
            let died = people * all / 365.0;
            town.birth_due += born;
            town.death_due += died;
            let (born, died) = (town.birth_due as u32, town.death_due as u32);
            town.birth_due -= f64::from(born);
            town.death_due -= f64::from(died);
            let died = died.min(town.population + born);
            town.population = town.population + born - died;
            town.born += born;
            town.died += died;
            for (held, rate) in town.deaths_by.iter_mut().zip(rates) {
                *held += f64::from(died) * rate / all.max(1e-12);
            }
            // Houses nobody lives in slowly fall down.
            let empty = town.houses - f64::from(town.population) / p.house_size;
            if empty > 0.0 {
                town.houses -= empty * p.house_decay_per_day;
            }
        }
        self.pass_on_coin();
        self.move_lords();
        if self.day.is_multiple_of(p.review_days) {
            if !p.births_by_pay.is_empty() {
                let share = (p.review_days as f64 / (365.0 * p.births_by_pay_memory)).min(1.0);
                for s in 0..self.settlements.len() {
                    let Some(pay) = self.pay_here(s) else { continue };
                    let town = &mut self.settlements[s];
                    town.living += (pay - town.living) * if town.living > 0.0 { share } else { 1.0 };
                }
            }
            for s in 0..self.settlements.len() {
                self.settle(s);
                self.change_trades(s);
            }
            for from in 0..self.settlements.len() {
                self.consider_moving(from);
                if self.config.moving.is_none() {
                    self.seek_town(from);
                }
            }
            self.seek_pay();
            self.consider_founding();
            self.resize();
        }
    }

    /// Coin left where nobody lives goes to heirs in the nearest town that has
    /// people, so that it stays in use.
    fn pass_on_coin(&mut self) {
        for from in 0..self.settlements.len() {
            let town = &mut self.settlements[from];
            // A market abroad is not a deserted town: its coin is its own.
            if town.outside.is_some() {
                continue;
            }
            if town.population == 0 {
                // What the workshops and the market held is left behind too.
                for site in &mut town.sites {
                    town.household_cash += std::mem::take(&mut site.cash).max(0.0);
                    (site.made, site.level) = (0.0, 0.0);
                }
                town.household_cash += std::mem::take(&mut town.treasury);
                // The market's debts are met first, or whoever settles here
                // again would have a market that cannot pay for their grain.
                let held = town.market_cash.max(-town.household_cash.max(0.0));
                town.market_cash -= held;
                town.household_cash += held;
            }
            if town.population > 0 || town.household_cash <= 0.0 {
                continue;
            }
            let heirs = (0..self.settlements.len())
                .filter(|&to| self.settlements[to].population > 0)
                .min_by_key(|&to| self.routes[0].get(from, to).map_or(u32::MAX, |r| r.days));
            if let Some(to) = heirs {
                let coin = std::mem::take(&mut self.settlements[from].household_cash);
                self.settlements[to].household_cash += coin;
            }
        }
    }

    /// A lord whose town is deserted takes the largest town without one.
    fn move_lords(&mut self) {
        for l in 0..self.lords.len() {
            let old = self.lords[l].seat;
            if self.settlements[old].population > 0 {
                continue;
            }
            let new = (0..self.settlements.len())
                .filter(|&s| self.settlements[s].population > 0 && self.lords.iter().all(|o| o.seat != s))
                .max_by_key(|&s| self.settlements[s].population);
            if let Some(new) = new {
                self.lords[l].seat = new;
                self.retarget(old);
                self.retarget(new);
            }
        }
    }

    /// Some of a hungry town's households weigh up leaving.
    fn consider_moving(&mut self, from: usize) {
        let p = &self.config.people;
        let town = &self.settlements[from];
        if town.population == 0 || town.comfort >= p.content {
            return;
        }
        // Better fed and nearer draws more. News is of places within reach.
        let choices: Vec<(f64, usize, u32)> = (0..self.settlements.len())
            .filter_map(|to| {
                let there = &self.settlements[to];
                let gain = there.comfort - town.comfort;
                let days = self.routes[0].get(from, to)?.days;
                (to != from && there.population > 0 && gain >= p.better_by && days <= p.hear_days)
                    .then(|| (gain * gain * (1.0 + self.built(to, |w| w.draw)) / (1.0 + f64::from(days) / f64::from(p.hear_days)), to, days))
            })
            .collect();
        let total: f64 = choices.iter().map(|c| c.0).sum();
        if total <= 0.0 {
            return;
        }
        let wanting = f64::from(town.population) * p.move_share / f64::from(cohort(p.group, town.population));
        // A part of a group is a chance of one; else a village, where a twentieth
        // is less than a group, would empty faster than a town.
        let groups = if p.part_groups { wanting as u32 + u32::from(self.rng.unit() < wanting.fract()) } else { wanting.round().max(1.0) as u32 };
        for _ in 0..groups {
            let mut mark = self.rng.unit() * total;
            let choice = choices.iter().find(|c| {
                mark -= c.0;
                mark < 0.0
            });
            let &(_, to, days) = choice.unwrap_or(&choices[0]);
            if !self.turned_away(to) {
                let tied = self.tied(from);
                let tied = tied > 0.0 && self.rng.unit() < tied;
                self.try_move(from, to, days, true, tied);
            }
        }
    }

    /// What a day's work in a town buys, in meals, marked down by the share
    /// of its workers for whom there is no place.
    pub fn real_wage(&self, s: usize) -> f64 {
        let town = &self.settlements[s];
        let trades = town.sites.len().min(town.groups.len());
        let workers: f64 = town.groups[..trades].iter().map(|g| g.people).sum();
        if workers <= 0.0 {
            return 0.0;
        }
        let pay = town.groups[..trades].iter().map(|g| g.earns * g.people).sum::<f64>() / workers;
        // The cheapest meal to be had.
        let meal = |stocked: bool| {
            let goods = self.config.goods.iter().enumerate().filter(|(g, good)| good.food > 0.0 && (!stocked || town.stock[*g] >= 1.0));
            goods.map(|(g, good)| if stocked { self.price(s, g) / good.food } else { good.base_price / good.food }).min_by(f64::total_cmp)
        };
        let meal = meal(true).or_else(|| meal(false)).unwrap_or(1.0);
        let idle: f64 = (0..trades).map(|w| (town.groups[w].people - self.places(s, w) / self.config.labour.workforce).max(0.0)).sum();
        pay / meal.max(1e-9) * (1.0 - idle / workers).clamp(0.2, 1.0)
    }

    /// Some leave a smaller place for one at least twice its size that is
    /// tolerably fed: a city draws even when life there is harder.
    fn seek_town(&mut self, from: usize) {
        let p = &self.config.people;
        let town = &self.settlements[from];
        if p.town_pull <= 0.0 || town.population == 0 || (self.config.policies.serfdom && self.landlord(from).is_some()) {
            return;
        }
        let wage_pull = p.wage_pull;
        let here = if wage_pull { self.real_wage(from).max(1e-9) } else { 1.0 };
        // Larger places draw more, nearer ones too.
        let choices: Vec<(f64, usize, u32)> = (0..self.settlements.len())
            .filter_map(|to| {
                let there = &self.settlements[to];
                let days = self.routes[0].get(from, to)?.days;
                if !(there.population >= 2 * town.population && there.comfort >= p.content - p.better_by && days <= p.hear_days) {
                    return None;
                }
                // How much better a day's work pays there, if that is asked.
                let better = if wage_pull { self.real_wage(to) / here } else { 1.0 };
                (better >= 0.95).then(|| (better.min(3.0) * f64::from(there.population) * (1.0 + self.built(to, |w| w.draw)) / (1.0 + f64::from(days) / f64::from(p.hear_days)), to, days))
            })
            .collect();
        let total: f64 = choices.iter().map(|c| c.0).sum();
        if total <= 0.0 {
            return;
        }
        let groups = f64::from(town.population) * p.town_pull * (1.0 - self.tied(from)) / f64::from(cohort(p.group, town.population));
        // A part of a group is a chance of one.
        let groups = groups as u32 + u32::from(self.rng.unit() < groups.fract());
        for _ in 0..groups {
            let mut mark = self.rng.unit() * total;
            let choice = choices.iter().find(|c| {
                mark -= c.0;
                mark < 0.0
            });
            let &(_, to, days) = choice.unwrap_or(&choices[0]);
            if !self.turned_away(to) {
                self.try_move(from, to, days, false, false);
            }
        }
    }

    /// What a newcomer is told of a place: a day's pay there, in coin a head over
    /// all who work, times the chance of a place.
    pub fn hope(&self, s: usize) -> f64 {
        let town = &self.settlements[s];
        let workers = self.owners(s).unwrap_or(town.groups.len());
        let people: f64 = town.groups[..workers].iter().map(|g| g.people).sum();
        if people <= 0.0 {
            return 0.0;
        }
        let pay = town.groups[..workers].iter().map(|g| g.earns * g.people).sum::<f64>() / people;
        let idle: f64 = (0..town.sites.len()).map(|w| (town.groups[w].people - self.places(s, w) / self.config.labour.workforce).max(0.0)).sum();
        pay * (1.0 - idle / people).clamp(0.0, 1.0)
    }

    /// Where a newcomer with no trade starts, and how much room each has: work
    /// that is asked for and wants hands, never the land. Where nothing is open
    /// they live as the town's labourers and servants do.
    fn starts(&self, s: usize) -> Vec<(usize, f64)> {
        let town = &self.settlements[s];
        let workforce = self.config.labour.workforce;
        let crafts = (0..town.sites.len()).filter(|&w| self.config.recipes[town.sites[w].recipe].land.is_empty() && town.sites[w].level > 0.0);
        let mut open: Vec<(usize, f64)> = crafts.map(|w| (w, self.places(s, w) * town.sites[w].level - self.workers(s, w))).collect();
        let first = town.sites.len();
        let services = || self.config.services.iter().enumerate().filter(|(_, x)| x.post.is_none());
        open.extend(services().map(|(i, x)| (first + i, town.service_wanted[i] / x.per_worker - self.serving(s, i))));
        open.retain(|x| x.1 > 0.0);
        for x in &mut open {
            x.1 /= workforce;
        }
        if open.is_empty() {
            open = services().map(|(i, _)| (first + i, town.groups[first + i].people.max(1e-3))).collect();
        }
        open
    }

    /// Some of each trade go where they hope to earn more, and some go abroad.
    /// The worst paid go first, as the gap is widest for them. Owners stay.
    fn seek_pay(&mut self) {
        let Some(m) = self.config.moving.clone() else { return };
        let (review, hear) = (self.config.people.review_days as f64 / 365.0, self.config.people.hear_days);
        let home: Vec<usize> = (0..self.settlements.len()).filter(|&s| self.settlements[s].outside.is_none() && self.settlements[s].population > 0).collect();
        let hope: Vec<f64> = (0..self.settlements.len()).map(|s| self.hope(s)).collect();
        let size: Vec<f64> = (0..self.settlements.len()).map(|s| if home.contains(&s) { self.townsfolk(s) } else { 0.0 }).collect();
        let abroad = by_line(&m.abroad, self.year()).unwrap_or(0.0) * review;
        for &from in &home {
            let workers = self.owners(from).unwrap_or(self.settlements[from].groups.len());
            // News of a place goes by how many live there and how near it is.
            let heard: Vec<(usize, u32, f64)> = home
                .iter()
                .filter_map(|&to| {
                    let days = if to == from { 0 } else { self.routes[0].get(from, to)?.days };
                    (days <= hear).then(|| (to, days, size[to] / (1.0 + f64::from(days) / f64::from(hear))))
                })
                .collect();
            let all: f64 = heard.iter().map(|x| x.2).sum();
            let mut ways: Vec<(f64, usize, Option<(usize, u32)>)> = Vec::new();
            let groups = &self.settlements[from].groups[..workers];
            let people: f64 = groups.iter().map(|g| g.people).sum();
            ways.extend(groups.iter().enumerate().map(|(k, g)| (g.people * abroad, k, None)));
            // How many go is by how much better the one place pays than the other, like for like, as it was measured.
            for &(to, days, weight) in heard.iter().filter(|x| hope[x.0] > hope[from]) {
                // Next to no pay at home counts as a tenth of what is hoped for.
                let gap = |own: f64| (hope[to] / own.max(hope[to] / 10.0)).ln().max(0.0);
                let going = people * m.answer * review * gap(hope[from]) * weight / all.max(1e-9);
                // Who goes is by how much each stands to gain, of trades with a head to send.
                let gains = || groups.iter().enumerate().filter(|(_, g)| g.people >= 1.0).map(|(k, g)| (k, g.people * gap(g.earns)));
                let gain: f64 = gains().map(|x| x.1).sum();
                if gain > 0.0 {
                    ways.extend(gains().map(|(k, x)| (going * x / gain, k, Some((to, days)))));
                }
            }
            let total: f64 = ways.iter().map(|x| x.0).sum();
            let heads = total as u32 + u32::from(self.rng.unit() < total.fract());
            for _ in 0..heads {
                let mut mark = self.rng.unit() * total;
                let way = ways.iter().find(|x| {
                    mark -= x.0;
                    mark < 0.0
                });
                let &(_, k, to) = way.unwrap_or(&ways[0]);
                self.leave_trade(from, k, to);
            }
        }
    }

    /// One head leaves a trade, for another place or abroad. Going abroad, they
    /// leave their coin with their kin.
    fn leave_trade(&mut self, from: usize, k: usize, to: Option<(usize, u32)>) {
        let town = &mut self.settlements[from];
        if town.groups[k].people < 1.0 || town.population < 2 {
            return;
        }
        let (purse, hungry) = (town.groups[k].purse.max(0.0) / town.groups[k].people, town.groups[k].hungry);
        let p = &self.config.people;
        let Some((to, days)) = to else {
            town.groups[k].people -= 1.0;
            town.population -= 1;
            town.moved_out += 1;
            return;
        };
        // Who has not the cost of the way walks it with what they have: how many go is
        // counted from those who came, so they are not held back again here.
        let journey = (f64::from(days) * p.travel_cost_per_day).min(purse);
        let (size, empty, own) = (p.house_size, p.empty_house_cost, p.own_labour);
        if self.turned_away(to) {
            return;
        }
        let starts = self.starts(to);
        let room: f64 = starts.iter().map(|x| x.1).sum();
        let mut mark = self.rng.unit() * room;
        let Some(&(start, _)) = starts
            .iter()
            .find(|x| {
                mark -= x.1;
                mark < 0.0
            })
            .or(starts.first())
        else {
            return;
        };
        let town = &mut self.settlements[from];
        town.groups[k].people -= 1.0;
        town.groups[k].purse -= purse;
        town.population -= 1;
        town.moved_out += 1;
        let mut carried = purse - journey;
        self.hand(Holder::Households(from), Holder::Households(to), carried);
        let there = &mut self.settlements[to];
        // They take a room that stands empty, or lodge with those they work for.
        let free = there.houses * size - f64::from(there.population) >= 1.0;
        there.population += 1;
        there.moved_in += 1;
        let rent = if free { (empty / size * (1.0 - own)).min(carried) } else { 0.0 };
        carried -= rent;
        there.groups[start].join(1.0, hungry);
        there.groups[start].people += 1.0;
        there.groups[start].purse += carried;
        if rent > 0.0 {
            self.pay_builders(to, rent);
        }
    }

    /// The strictest of the bonds in force this year.
    fn bond(&self, of: impl Fn(&crate::config::Bond) -> f64) -> f64 {
        let year = self.year();
        let now = self.config.policies.bonds.iter().filter(|b| year >= b.from_year && (b.until_year == 0 || year < b.until_year));
        now.map(of).fold(0.0, f64::max)
    }

    /// Share of a place's people tied to their lord's land. A town's are free.
    pub fn tied(&self, s: usize) -> f64 {
        if self.settlements[s].population >= self.config.policies.free_from_people { 0.0 } else { self.bond(|b| b.bound) }
    }

    /// Whether a party finds a town's gates shut to it.
    fn turned_away(&mut self, to: usize) -> bool {
        let share = self.bond(|b| b.turned_away);
        share > 0.0 && self.settlements[to].population >= self.config.policies.free_from_people && self.rng.unit() < share
    }

    /// One group sets out, if it can pay. Of the hungry, some who cannot go
    /// anyway.
    fn try_move(&mut self, from: usize, to: usize, days: u32, desperate: bool, tied: bool) {
        let p = self.config.people.clone();
        let size = cohort(p.group, self.settlements[from].population).min(self.settlements[from].population);
        if size == 0 {
            return;
        }
        let movers = f64::from(size);
        let town = &self.settlements[from];
        let purse = town.household_cash / f64::from(town.population) * movers;
        let journey = f64::from(days) * p.travel_cost_per_day * movers;
        let there = &self.settlements[to];
        let free = (there.houses * p.house_size - f64::from(there.population)).clamp(0.0, movers);
        let house = (free * p.empty_house_cost + (movers - free) * p.house_cost) / p.house_size;
        let can_pay = purse >= journey + house * (1.0 - p.own_labour);
        let bound = tied || self.config.policies.serfdom && self.landlord(from).is_some();
        if (bound && (can_pay || !desperate)) || !can_pay && (!desperate || self.rng.unit() >= p.destitute_share) {
            return;
        }
        // Those who cannot pay walk with what they have and find no roof.
        let carried = purse - journey.min(purse);
        self.hand(Holder::Households(from), Holder::Households(to), carried);
        self.settlements[from].population -= size;
        self.settlements[from].moved_out += size;
        let there = &mut self.settlements[to];
        there.population += size;
        there.moved_in += size;
        if can_pay {
            there.houses += (movers - free) / p.house_size;
            let coin = (house * (1.0 - p.own_labour)).min(carried).max(0.0);
            self.pay_builders(to, coin);
        }
    }

    /// Fits workshops and markets to the number of people there now.
    fn resize(&mut self) {
        self.share_land();
        for s in 0..self.settlements.len() {
            if self.settlements[s].outside.is_some() {
                continue;
            }
            let population = self.settlements[s].population;
            // Shares are taken before any workshop is moved.
            let naturals: Vec<f64> = (0..self.settlements[s].sites.len())
                .map(|w| {
                    let site = &self.settlements[s].sites[w];
                    let trade = crate::limit(&self.config, &self.holdings[s].land, site.recipe, population);
                    let all: f64 = self.alike(s, w).map(|x| x.natural).sum();
                    let share = if all > 0.0 { site.natural / all } else { 1.0 / self.alike(s, w).count() as f64 };
                    trade * share
                })
                .collect();
            for (site, natural) in self.settlements[s].sites.iter_mut().zip(naturals) {
                // Scaled, so that a size set by hand keeps its proportion.
                // What owners added keeps its own size.
                let own = (site.capacity - site.added).max(0.0);
                site.capacity = site.added + if site.natural > 0.0 { own * natural / site.natural } else { natural };
                site.natural = natural;
            }
            // A town lays out more stalls and berths as it grows. They stay if
            // it shrinks, and a number set by hand is only ever added to.
            let (stalls, berths) = if self.config.market.room_grows { crate::room_for_people(&self.config, population) } else { (0, 0) };
            let town = &mut self.settlements[s];
            town.stalls += stalls.saturating_sub(town.laid_out.0);
            town.berths += berths.saturating_sub(town.laid_out.1);
            town.laid_out = (town.laid_out.0.max(stalls), town.laid_out.1.max(berths));
            // Stores are built or let fall as the town grows or shrinks.
            let room = 1.0 + self.built(s, |w| w.room);
            let town = &mut self.settlements[s];
            for ((space, &added), kind) in town.space.iter_mut().zip(&town.added_space).zip(&self.config.stores) {
                let fitted = kind.room(population) * room;
                *space = added + (*space - added).max(fitted) * 0.9 + fitted * 0.1;
            }
            self.open_trades(s);
            self.retarget(s);
            self.settlements[s].market_float = self.config.market.market_coin_per_head * f64::from(population);
        }
    }
}

/// How many set out together: the pack's group, or more from a great town, so
/// that a city takes no more reckoning than a small one.
fn cohort(group: u32, population: u32) -> u32 {
    group.max(population / 500)
}

#[cfg(test)]
mod tests {
    use crate::Config;

    #[test]
    fn births_go_by_pay_within_what_was_seen() {
        let mut p = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap().people;
        assert_eq!(p.births(2.0, 1500), p.births_per_year);
        p.births_by_pay = vec![[1.0, 0.03], [2.0, 0.04]];
        p.births_by_pay_years = [0, 1750];
        assert_eq!([0.5, 1.0, 2.0, 9.0].map(|x| p.births(x, 1500)), [0.03, 0.03, 0.04, 0.04]);
        assert!((p.births(1.5, 1500) - 0.035).abs() < 1e-12);
        assert_eq!([p.births(0.0, 1500), p.births(1.0, 1800)], [p.births_per_year; 2]);
    }

    #[test]
    fn a_district_is_no_town_until_its_trades_gather() {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        let spinner = c.recipes.iter().position(|r| r.name == "spinner").unwrap();
        c.recipes[spinner].upgrades = vec![crate::config::Upgrade { name: "mill".into(), from_year: 1900, gain: 1.0, cost_days: 1.0, materials: Default::default(), material_ids: Vec::new() }];
        let mut w = crate::World::new(c);
        let s = w.config.map.towns_at_opening();
        let (old, first) = (w.townsfolk(s), w.townsfolk(0));
        w.config.countryside = Some(crate::config::Countryside { trades: vec!["spinner".into()], mills: vec!["mill".into()] });
        // Half the district spins; nothing else has changed.
        let half = w.settlements[s].groups.iter().map(|g| g.people).sum::<f64>();
        let k = w.settlements[s].sites.iter().position(|x| x.recipe == spinner).unwrap();
        w.settlements[s].groups[k].people += half;
        w.settlements[s].population *= 2;
        let scattered = w.townsfolk(s);
        assert!(scattered < old + half / 2.0, "{scattered} {old}");
        assert_eq!(w.townsfolk(0), first);
        // Machines bring the spinners together, and servants with them.
        w.settlements[s].sites[k].gear = vec![1.0];
        assert!(w.townsfolk(s) > scattered + half, "{} {scattered}", w.townsfolk(s));
    }

    #[test]
    fn they_go_where_pay_is_hoped_for_and_start_at_the_bottom() {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.labour.settle_days = 0;
        c.moving = Some(crate::config::Moving { answer: 1.0, abroad: Vec::new() });
        let mut w = crate::World::new(c);
        for s in 0..w.settlements.len() {
            let pay = if s == 0 { 10.0 } else { 1.0 };
            w.settlements[s].groups.iter_mut().for_each(|g| (g.earns, g.purse) = (pay, 50.0 * g.people));
            w.settlements[s].household_cash = w.settlements[s].groups.iter().map(|g| g.purse).sum();
        }
        let people = |w: &crate::World| w.settlements.iter().map(|t| t.population).sum::<u32>();
        let of = |w: &crate::World, k: usize| w.settlements[0].groups[k].people;
        let (farm, owners) = (w.settlements[0].sites.iter().position(|x| !w.config.recipes[x.recipe].land.is_empty()).unwrap(), w.owners(0).unwrap());
        let (all, coin, here) = (people(&w), w.total_money(), w.settlements[0].population);
        let before = (of(&w, farm), of(&w, owners));
        w.seek_pay();
        assert!(w.settlements[0].population > here && people(&w) == all);
        assert!((w.total_money() - coin).abs() < 1e-6);
        assert_eq!((of(&w, farm), of(&w, owners)), before);
        // The penniless walk there all the same.
        let here = w.settlements[0].population;
        for s in 1..w.settlements.len() {
            w.settlements[s].groups.iter_mut().for_each(|g| g.purse = 0.0);
            let left = std::mem::take(&mut w.settlements[s].household_cash);
            w.settlements[s].treasury += left;
        }
        w.seek_pay();
        assert!(w.settlements[0].population > here && (w.total_money() - coin).abs() < 1e-6);
        // Abroad they go from everywhere, and leave their coin behind.
        w.config.moving = Some(crate::config::Moving { answer: 0.0, abroad: vec![(1400, 1.0)] });
        w.seek_pay();
        assert!(people(&w) < all && (w.total_money() - coin).abs() < 1e-6);
    }
}
