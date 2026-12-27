//! Taxes and lords. A share of the coin households do not need goes to a
//! treasury. Part returns as relief to hungry towns; the rest pays lords, who
//! buy luxuries where they sit and keep a household there. No coin appears or
//! vanishes.

use crate::stock_days;
use crate::{daily_use, World};

/// A lord with a purse, seated in one town.
#[derive(Clone, Debug)]
pub struct Lord {
    pub seat: usize,
    pub purse: f64,
    /// The good in fashion with them.
    pub favourite: usize,
}

impl World {
    /// Lords sit in the largest towns, one each.
    pub(crate) fn seat_lords(&mut self) {
        let mut towns: Vec<usize> = (0..self.settlements.len()).collect();
        towns.sort_by_key(|&s| std::cmp::Reverse(self.settlements[s].population));
        let lords: Vec<Lord> = towns
            .into_iter()
            .take(self.config.elite.lords)
            .map(|seat| Lord { seat, purse: 0.0, favourite: self.fancy() })
            .collect();
        self.lords = lords;
        for s in 0..self.settlements.len() {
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

    /// The stock a town's market aims for, lords' demand included, and which
    /// goods it has any use for.
    pub(crate) fn retarget(&mut self, s: usize) {
        let town = &self.settlements[s];
        let works: Vec<(usize, f64)> = town.sites.iter().enumerate().map(|(w, site)| (site.recipe, site.capacity * self.tech_factor(s, w))).collect();
        let mut demand = daily_use(&self.config, town.population, &works, &town.taste);
        for lord in self.lords.iter().filter(|l| l.seat == s) {
            for (g, daily) in demand.iter_mut().enumerate() {
                *daily += self.craving(lord, g);
            }
        }
        for (g, daily) in demand.iter_mut().enumerate() {
            *daily += self.wear_a_day(s, g);
        }
        for (g, daily) in demand.into_iter().enumerate() {
            let made = works.iter().any(|&(r, capacity)| {
                capacity > 0.0 && self.config.recipes[r].output == self.config.goods[g].name
            });
            let town = &mut self.settlements[s];
            town.daily[g] = daily;
            town.used[g] = daily > 0.0;
            town.made_here[g] = made;
            town.target[g] = (daily * stock_days(&self.config, g)).max(self.config.market.min_stock);
        }
    }

    /// One day of collecting and spending.
    pub(crate) fn rule(&mut self) {
        let tax = self.config.tax.clone();
        let mut taken = 0.0;
        for s in 0..self.settlements.len() {
            self.settle(s);
            // Each trade is taxed on what it holds beyond its needs.
            let town = &mut self.settlements[s];
            let mut due = 0.0;
            for group in &mut town.groups {
                let owed = (group.purse - tax.free_per_head * group.people).max(0.0) * tax.rate_per_day;
                group.purse -= owed;
                due += owed;
            }
            town.household_cash -= due;
            town.tax_paid += due;
            taken += due;
        }
        self.treasury += taken;
        self.relieve(taken * tax.relief_share);
        self.fund_posts(taken * tax.posts_share);
        // The rest of the day's takings, and anything left over, to the lords.
        if !self.lords.is_empty() {
            let each = self.treasury / self.lords.len() as f64;
            for lord in &mut self.lords {
                lord.purse += each;
                self.treasury -= each;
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
            // lands, so that rent does not all gather at the seat.
            let wages = self.lords[l].purse * elite.household_share;
            self.lords[l].purse -= wages;
            let held: Vec<usize> = (0..self.settlements.len()).filter(|&t| self.landlord(t) == Some(l)).collect();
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
                if want > 0.0 {
                    let (got, spent) = self.take(seat, g, want, self.lords[l].purse);
                    self.lords[l].purse -= spent;
                    self.totals.eaten[g] += got;
                    self.totals.lordly[g] += got;
                }
            }
        }
    }

    /// Shares `amount` among hungry towns, by how many mouths go unfed.
    fn relieve(&mut self, amount: f64) {
        let content = self.config.people.content;
        let need: Vec<f64> = self
            .settlements
            .iter()
            .map(|s| {
                if s.comfort < content {
                    f64::from(s.population) * (content - s.comfort)
                } else {
                    0.0
                }
            })
            .collect();
        let total: f64 = need.iter().sum();
        if total <= 0.0 {
            return;
        }
        let owners: Vec<Option<usize>> = (0..self.settlements.len()).map(|s| self.owners(s)).collect();
        for ((town, share), owners) in self.settlements.iter_mut().zip(need).zip(owners) {
            let dole = amount * share / total;
            town.household_cash += dole;
            town.relief_got += dole;
            self.treasury -= dole;
            // Relief is for working households, not the owners.
            let hands: f64 = town.groups.iter().enumerate().filter(|g| Some(g.0) != owners).map(|g| g.1.people).sum();
            for (k, group) in town.groups.iter_mut().enumerate() {
                if Some(k) != owners && hands > 0.0 {
                    group.purse += dole * group.people / hands;
                }
            }
        }
    }
}
