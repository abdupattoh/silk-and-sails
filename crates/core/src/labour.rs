//! Households by trade. Each town's people are divided among the industries
//! it has. A trade makes only as much as its people can work, earns what its
//! industry sells beyond the cost of inputs, and buys from its own purse.
//! Every so often some move from poorly paid work to better.
//!
//! `household_cash` stays the town's total; the purses divide it up. Coin that
//! reaches the town in other ways (tolls, travellers, relief) is shared out by
//! head, and coin that leaves it comes out of the purses in proportion.

use crate::World;

/// The people of one trade in one town, in step with `sites`.
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub people: f64,
    pub purse: f64,
    /// Coin earned a head a day, smoothed over about a month.
    pub earns: f64,
    /// Share of their meals eaten yesterday.
    pub fed: f64,
    /// Wages taken home since the purses were last made up.
    pub(crate) takings: f64,
}

impl World {
    /// Units a day one worker of a trade can make.
    pub fn per_worker(&self, recipe: usize) -> f64 {
        self.config.recipes[recipe].per_worker
    }

    /// Those of a trade's households who work.
    pub fn workers(&self, s: usize, w: usize) -> f64 {
        self.settlements[s].groups[w].people * self.config.labour.workforce
    }

    /// Workers that would use all a town's room for an industry.
    pub fn places(&self, s: usize, w: usize) -> f64 {
        let site = &self.settlements[s].sites[w];
        site.capacity / self.per_worker(site.recipe).max(1e-9)
    }

    /// Brings the groups into line with the town's people and coin.
    pub(crate) fn settle(&mut self, s: usize) {
        let town = &mut self.settlements[s];
        let population = f64::from(town.population);
        let count = town.groups.len() as f64;
        let held: f64 = town.groups.iter().map(|g| g.people).sum();
        // Births, deaths and moves fall on every trade alike.
        for group in &mut town.groups {
            group.people = if held > 0.0 { group.people * population / held } else { population / count };
        }
        let purses: f64 = town.groups.iter().map(|g| g.purse).sum();
        let cash = town.household_cash;
        let share = cash - purses;
        for group in &mut town.groups {
            if population <= 0.0 {
                group.purse = 0.0;
            } else if share >= 0.0 {
                group.purse += share * group.people / population;
            } else {
                group.purse *= cash.max(0.0) / purses.max(1e-9);
            }
        }
    }

    /// A trade's industry pays its people. Part of it goes round the town, as
    /// lodging, odd jobs and local services do, and is shared out by head.
    pub(crate) fn earn(&mut self, s: usize, w: usize, coin: f64) {
        let own = coin * (1.0 - self.config.labour.shared_income);
        let town = &mut self.settlements[s];
        town.household_cash += coin;
        let group = &mut town.groups[w];
        group.purse += own;
        group.takings += own;
    }

    /// Notes what each trade took home today.
    pub(crate) fn reckon(&mut self, s: usize) {
        for group in &mut self.settlements[s].groups {
            let today = std::mem::take(&mut group.takings) / group.people.max(1.0);
            group.earns += (today - group.earns) / 30.0;
        }
    }

    /// Divides a new town's people by what it needs made, and its coin by head.
    pub(crate) fn staff(&mut self, s: usize) {
        let need: Vec<f64> = self.settlements[s]
            .sites
            .iter()
            .map(|site| {
                let output = self.config.recipes[site.recipe].output_id;
                let wanted = site.capacity.min(self.settlements[s].daily[output]);
                wanted / self.per_worker(site.recipe).max(1e-9) + 1.0
            })
            .collect();
        let total: f64 = need.iter().sum();
        let town = &mut self.settlements[s];
        let population = f64::from(town.population);
        town.groups = need
            .into_iter()
            .map(|n| Group { people: population * n / total, fed: 1.0, ..Group::default() })
            .collect();
        self.settle(s);
    }

    /// What one more worker of a trade could expect to earn in a day.
    fn prospect(&self, s: usize, w: usize) -> f64 {
        let recipe = &self.config.recipes[self.settlements[s].sites[w].recipe];
        let output = recipe.output_id;
        let price = self.price(s, output);
        let town = &self.settlements[s];
        // No work without something to work on.
        if recipe.input_ids.iter().any(|&(g, n)| town.stock[g] < n) {
            return 0.0;
        }
        let cost: f64 = recipe.input_ids.iter().map(|&(g, n)| self.price(s, g) * n).sum();
        if !self.worth_making(s, output, price, cost) {
            return 0.0;
        }
        // Too many for the room there is share what it yields.
        let crowding = (self.places(s, w) / self.workers(s, w).max(1.0)).min(1.0);
        (price - cost).max(0.0) * self.per_worker(town.sites[w].recipe) * crowding
    }

    /// Some leave poorly paid trades for better ones that have room.
    pub(crate) fn change_trades(&mut self, s: usize) {
        let population = f64::from(self.settlements[s].population);
        if population <= 0.0 {
            return;
        }
        let trades = self.settlements[s].groups.len();
        // What people have been taking home, against what each trade could
        // pay one more.
        let groups = &self.settlements[s].groups;
        let value: Vec<f64> = groups.iter().map(|g| g.earns).collect();
        let mean: f64 = groups.iter().map(|g| g.earns * g.people).sum::<f64>() / population;
        let draw: Vec<f64> = (0..trades)
            .map(|w| (self.prospect(s, w) - mean).max(0.0) * self.places(s, w))
            .collect();
        let pull: f64 = draw.iter().sum();
        if pull <= 0.0 || mean <= 0.0 {
            return;
        }
        let share = self.config.labour.change_share;
        let town = &mut self.settlements[s];
        let (mut people, mut purse) = (0.0, 0.0);
        for (group, &v) in town.groups.iter_mut().zip(&value) {
            let leaving = share * ((mean - v) / mean).clamp(0.0, 1.0);
            let (n, coin) = (group.people * leaving, group.purse * leaving);
            group.people -= n;
            group.purse -= coin;
            people += n;
            purse += coin;
        }
        for (group, &d) in town.groups.iter_mut().zip(&draw) {
            group.people += people * d / pull;
            group.purse += purse * d / pull;
        }
    }
}
