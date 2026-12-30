//! The town market as a dealer. Its price for a good falls as its stock
//! rises, and a lot of any size costs the area under that curve, so buying
//! back what was just sold moves the same coin both ways. The dealer's own
//! margin is the only difference between the two.

use crate::{Report, World};

/// The most steps in working out what a lot costs.
const FINE: u32 = 32;
const ROUGH: u32 = 3;

impl World {
    /// The going price of a good, between what the market pays and asks.
    pub fn price(&self, s: usize, g: usize) -> f64 {
        self.price_at(s, g, self.settlements[s].stock[g])
    }

    /// What a unit would be priced at if the market held `stock` of it.
    pub(crate) fn price_at(&self, s: usize, g: usize, stock: f64) -> f64 {
        (self.config.goods[g].base_price * self.scarcity_at(s, g, stock) * self.wealth(s, g)).min(self.ceiling(s, g))
    }

    /// The most a good may sell for here, by law.
    fn ceiling(&self, s: usize, g: usize) -> f64 {
        let (cap, good) = (self.config.policies.food_price_cap, &self.config.goods[g]);
        if cap > 0.0 && good.food > 0.0 && self.settlements[s].outside.is_none() {
            good.base_price * cap
        } else {
            f64::INFINITY
        }
    }

    /// Buying price as a share of the going price.
    pub(crate) fn ask(&self) -> f64 {
        1.0 + self.config.market.margin / 2.0
    }

    /// Selling price as a share of the going price.
    pub(crate) fn bid(&self) -> f64 {
        1.0 - self.config.market.margin / 2.0
    }

    /// The lowest a trader pays for a unit.
    fn reserve_of(&self, s: usize, g: usize) -> f64 {
        let usual = self.config.goods[g].base_price * self.config.market.reserve_price;
        let town = &self.settlements[s];
        // Only a surplus of its own: scarce stock keeps the usual floor.
        if self.config.market.poor_sell_cheaper && town.outside.is_none() && town.made_here[g] && town.stock[g] > town.target[g] {
            usual * self.money_level(s).min(1.0)
        } else {
            usual
        }
    }

    /// What a trader pays a market for a good.
    pub fn asking(&self, s: usize, g: usize) -> f64 {
        self.price(s, g).max(self.reserve_of(s, g)) * self.ask()
    }

    /// The area under the price curve between two levels of stock, never
    /// counting a unit at less than `least`.
    fn area(&self, s: usize, g: usize, from: f64, to: f64, least: f64, most_steps: u32) -> f64 {
        // Two-point Gauss on short steps: exact enough for any sensitivity.
        let step = self.settlements[s].target[g] * 0.25;
        let steps = if to - from <= step { 1 } else { (((to - from) / step.max(1e-9)).ceil() as u32).min(most_steps) };
        let width = (to - from) / f64::from(steps);
        // What does not change with the stock, worked out once.
        let factor = self.config.goods[g].base_price * self.wealth(s, g);
        let ceiling = self.ceiling(s, g);
        let mut sum = 0.0;
        for k in 0..steps {
            let middle = from + (f64::from(k) + 0.5) * width;
            for side in [-0.288_675, 0.288_675] {
                sum += (factor * self.scarcity_at(s, g, middle + side * width)).min(ceiling).max(least);
            }
        }
        sum * width / 2.0
    }

    pub(crate) fn take(&mut self, s: usize, g: usize, want: f64, budget: f64) -> (f64, f64) {
        self.draw(s, g, want, budget, false)
    }

    /// Buys from a market. With `reserved`, it will not go below its reserve.
    /// Returns the units got and the coin paid.
    pub(crate) fn draw(&mut self, s: usize, g: usize, want: f64, budget: f64, reserved: bool) -> (f64, f64) {
        let least = if reserved { self.reserve_of(s, g) } else { 0.0 };
        let ask = self.ask();
        let budget = if self.settlements[s].outside.is_some() { budget.min(self.abroad_wants(s)) } else { budget };
        let (mut got, mut cost) = (0.0, 0.0);
        // A lot trimmed to the budget can leave a little over to spend.
        for _ in 0..4 {
            let stock = self.settlements[s].stock[g];
            let spot = self.price(s, g).max(least) * ask;
            let mut lot = (want - got).min(stock).min((budget - cost) / spot);
            if lot <= 1e-9 {
                break;
            }
            let mut due = self.area(s, g, stock - lot, stock, least, FINE) * ask;
            if due > budget - cost {
                lot *= (budget - cost).max(0.0) / due;
                // The price curve is not straight, so never past the budget.
                due = (self.area(s, g, stock - lot, stock, least, FINE) * ask).min((budget - cost).max(0.0));
            }
            self.settlements[s].stock[g] -= lot;
            self.settlements[s].market_cash += due;
            got += lot;
            cost += due;
        }
        (got, cost)
    }

    /// The share of the going price a market can still pay: all of it while it
    /// has coin, and less as its debt nears its limit.
    pub(crate) fn solvency(&self, s: usize) -> f64 {
        let town = &self.settlements[s];
        match self.config.market.credit_floats {
            Some(times) if town.outside.is_none() && town.market_cash < 0.0 => {
                let limit = times * self.config.market.market_coin_per_head * f64::from(town.population.max(1));
                (1.0 + town.market_cash / limit.max(1e-9)).clamp(0.0, 1.0)
            }
            _ => 1.0,
        }
    }

    /// The market buys everything offered, on credit if need be. Returns
    /// coins paid.
    pub(crate) fn give(&mut self, s: usize, g: usize, amount: f64) -> f64 {
        if amount <= 0.0 {
            return 0.0;
        }
        let stock = self.settlements[s].stock[g];
        let paid = self.area(s, g, stock, stock + amount, 0.0, FINE) * self.bid() * self.solvency(s);
        self.settlements[s].stock[g] += amount;
        self.settlements[s].market_cash -= paid;
        paid
    }

    /// What a market pays for a lot and then charges to have it back, for
    /// checking that the two agree.
    #[doc(hidden)]
    pub fn sell_and_buy_back(&mut self, s: usize, g: usize, amount: f64) -> (f64, f64) {
        // The sellers live in the town, so its coin does not change between.
        let paid = self.give(s, g, amount);
        self.settlements[s].household_cash += paid;
        let (_, charged) = self.take(s, g, amount, f64::MAX);
        self.settlements[s].household_cash -= charged;
        (paid, charged)
    }

    /// How much less a unit a load of `units` fetches than the price a trader
    /// remembers, going by the stock they saw.
    pub(crate) fn glut(&self, to: usize, g: usize, news: &Report, units: f64) -> f64 {
        let stock = news.stocks.get(g).copied().unwrap_or(self.settlements[to].target[g]);
        let spot = self.price_at(to, g, stock);
        if units <= 1e-9 || spot <= 0.0 {
            return 1.0;
        }
        // A trader only needs a rough idea.
        (self.area(to, g, stock, stock + units, 0.0, ROUGH) / (units * spot)).min(1.0)
    }
}
