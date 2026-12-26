//! Bottom-up trade simulation. One tick is one day.
//!
//! Money is a closed loop: coins are held by households, workshops, markets and
//! traders, and only ever move between them.
//!
//! - A market is a dealer with its own stock and cash. Its price for a good
//!   rises as stock falls, and all its prices fall when the town is short of
//!   money. It can buy on credit, so its cash may be negative.
//! - Workshops buy inputs from their market, sell what they make to it, and pay
//!   spare cash to local households as wages.
//! - Households spend on food first, then other needs.
//! - Traders buy in one market and sell in another. Tolls, upkeep and part of
//!   their savings go to local households.

pub mod config;
pub mod rng;

pub use config::Config;
use rng::Rng;

/// Price limits, as multiples of the base price.
const MIN_PRICE: f64 = 0.1;
const MAX_PRICE: f64 = 10.0;
/// Daily chance that an idle trader goes to look at another market anyway.
const CURIOSITY: f64 = 0.01;
/// Share of a remembered price a trader dares to count on.
const CAUTION: f64 = 0.85;
/// Daily chance that a ruined trader's place is taken by a newcomer.
const NEWCOMER: f64 = 0.05;
/// Daily chance that an idle trader acts on a reason to travel empty.
const EAGERNESS: f64 = 0.2;
/// Days of normal demand a market likes to hold, and the least it aims for.
const STOCK_DAYS: f64 = 5.0;
const MIN_TARGET: f64 = 10.0;
const MARKET_FLOAT: f64 = 5000.0;
const MIN_MONEY_LEVEL: f64 = 0.25;
const MAX_MONEY_LEVEL: f64 = 4.0;
const WORKSHOP_CASH: f64 = 300.0;
const HOUSEHOLD_CASH_PER_HEAD: f64 = 80.0;
const HISTORY_DAYS: usize = 1000;

#[derive(Clone, Debug)]
pub struct Site {
    pub recipe: usize,
    /// Share of capacity in use. Follows profit, slowly.
    pub level: f64,
    pub cash: f64,
    /// Output of the last day.
    pub made: f64,
}

#[derive(Clone, Debug)]
pub struct Settlement {
    pub stock: Vec<f64>,
    /// Stock at which the price equals the base price.
    pub target: Vec<f64>,
    /// Coins the town held at the start.
    pub opening_money: f64,
    pub market_cash: f64,
    pub household_cash: f64,
    pub sites: Vec<Site>,
    /// Share of meals eaten, and of other needs met, on the last day.
    pub fed: f64,
    pub supplied: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum Place {
    At(usize),
    Road { from: usize, to: usize, left: u32 },
}

/// A market's prices as they were seen on one day.
#[derive(Clone, Debug)]
pub struct Report {
    pub prices: Vec<f64>,
    pub day: u64,
}

#[derive(Clone, Debug)]
pub struct Trader {
    pub home: usize,
    pub place: Place,
    pub cash: f64,
    /// Good carried and how much of it.
    pub cargo: Option<(usize, f64)>,
    pub known: Vec<Report>,
}

#[derive(Clone, Debug)]
pub struct Day {
    /// Indexed by settlement, then good.
    pub price: Vec<Vec<f64>>,
    pub fed: Vec<f64>,
    pub supplied: Vec<f64>,
    /// Household cash per settlement.
    pub household_cash: Vec<f64>,
    pub on_road: usize,
    /// Units on the road, per good.
    pub carried: Vec<f64>,
}

/// Running totals per good.
#[derive(Clone, Debug)]
pub struct Totals {
    pub made: Vec<f64>,
    pub used: Vec<f64>,
    pub eaten: Vec<f64>,
    pub spoiled: Vec<f64>,
    pub shipped: Vec<f64>,
}

pub struct World {
    pub config: Config,
    pub day: u64,
    pub settlements: Vec<Settlement>,
    pub traders: Vec<Trader>,
    /// gossip[a][b] is the freshest news market `a` has of market `b`.
    pub gossip: Vec<Vec<Report>>,
    pub totals: Totals,
    pub history: Vec<Day>,
    rng: Rng,
}

impl World {
    pub fn new(config: Config) -> World {
        let mut rng = Rng::new(config.seed);
        let goods = config.goods.len();
        let towns = config.settlements.len();
        let settlements: Vec<Settlement> = (0..towns)
            .map(|s| {
                let target = targets(&config, s);
                let cfg = &config.settlements[s];
                let households = HOUSEHOLD_CASH_PER_HEAD * f64::from(cfg.commoners + cfg.burghers);
                Settlement {
                    opening_money: MARKET_FLOAT
                        + households
                        + WORKSHOP_CASH * cfg.sites.len() as f64,
                    stock: target.clone(),
                    target,
                    market_cash: MARKET_FLOAT,
                    household_cash: households,
                    sites: cfg
                        .sites
                        .keys()
                        .map(|name| Site {
                            recipe: config.recipes.iter().position(|r| &r.name == name).unwrap(),
                            level: 0.5,
                            cash: WORKSHOP_CASH,
                            made: 0.0,
                        })
                        .collect(),
                    fed: 1.0,
                    supplied: 1.0,
                }
            })
            .collect();
        // Everyone starts out believing all markets trade at base prices.
        let unknown: Vec<Report> = (0..towns)
            .map(|_| Report { prices: config.goods.iter().map(|g| g.base_price).collect(), day: 0 })
            .collect();
        let traders = (0..config.traders.count)
            .map(|_| {
                let home = rng.below(towns);
                Trader {
                    home,
                    place: Place::At(home),
                    cash: config.traders.starting_cash,
                    cargo: None,
                    known: unknown.clone(),
                }
            })
            .collect();
        let zero = vec![0.0; goods];
        World {
            day: 0,
            settlements,
            traders,
            gossip: vec![unknown; towns],
            totals: Totals {
                made: zero.clone(),
                used: zero.clone(),
                eaten: zero.clone(),
                spoiled: zero.clone(),
                shipped: zero,
            },
            history: Vec::new(),
            rng,
            config,
        }
    }

    pub fn price(&self, s: usize, g: usize) -> f64 {
        let town = &self.settlements[s];
        let ratio = town.target[g] / town.stock[g].max(1e-6);
        self.config.goods[g].base_price
            * ratio.powf(self.config.market.price_elasticity).clamp(MIN_PRICE, MAX_PRICE)
            * self.money_level(s)
    }

    /// How much money a town holds compared with the start, as a price factor.
    pub fn money_level(&self, s: usize) -> f64 {
        let town = &self.settlements[s];
        let held = town.market_cash
            + town.household_cash
            + town.sites.iter().map(|w| w.cash).sum::<f64>();
        (held / town.opening_money).clamp(MIN_MONEY_LEVEL, MAX_MONEY_LEVEL)
    }

    pub fn travel_days(&self) -> u32 {
        let days = self.config.market.road_km / 100.0 * self.config.transport.days_per_100km;
        (days.ceil() as u32).max(1)
    }

    pub fn total_money(&self) -> f64 {
        let towns: f64 = self
            .settlements
            .iter()
            .map(|s| s.market_cash + s.household_cash + s.sites.iter().map(|w| w.cash).sum::<f64>())
            .sum();
        towns + self.traders.iter().map(|t| t.cash).sum::<f64>()
    }

    /// Units of a good in markets and packs.
    pub fn goods_in_world(&self, g: usize) -> f64 {
        let stored: f64 = self.settlements.iter().map(|s| s.stock[g]).sum();
        let carried: f64 = self
            .traders
            .iter()
            .filter_map(|t| t.cargo)
            .filter(|&(good, _)| good == g)
            .map(|(_, amount)| amount)
            .sum();
        stored + carried
    }

    pub fn step(&mut self) {
        self.day += 1;
        self.spoil();
        for s in 0..self.settlements.len() {
            self.work(s);
            self.consume(s);
            self.pay_wages(s);
        }
        // Shuffle so that no trader always gets the first pick of a market.
        let mut order: Vec<usize> = (0..self.traders.len()).collect();
        for i in (1..order.len()).rev() {
            order.swap(i, self.rng.below(i + 1));
        }
        for i in order {
            self.act(i);
        }
        self.record();
    }

    fn spoil(&mut self) {
        for (g, good) in self.config.goods.iter().enumerate() {
            for town in &mut self.settlements {
                let lost = town.stock[g] * good.spoil;
                town.stock[g] -= lost;
                self.totals.spoiled[g] += lost;
            }
            for t in &mut self.traders {
                if let Some((carried, amount)) = &mut t.cargo {
                    if *carried == g {
                        let lost = *amount * good.spoil;
                        *amount -= lost;
                        self.totals.spoiled[g] += lost;
                    }
                }
            }
        }
    }

    /// The market sells up to `want` units. Returns units and coins owed.
    /// Priced in small lots, so large orders push the price up as they fill.
    fn take(&mut self, s: usize, g: usize, want: f64, mut budget: f64) -> (f64, f64) {
        let (mut got, mut cost) = (0.0, 0.0);
        while want - got > 1e-9 {
            let price = self.price(s, g);
            let lot = (want - got)
                .min(1.0)
                .min(self.settlements[s].stock[g])
                .min(budget / price);
            if lot <= 1e-9 {
                break;
            }
            self.settlements[s].stock[g] -= lot;
            self.settlements[s].market_cash += price * lot;
            budget -= price * lot;
            got += lot;
            cost += price * lot;
        }
        (got, cost)
    }

    /// The market buys everything offered, on credit if need be. Returns
    /// coins paid.
    fn give(&mut self, s: usize, g: usize, amount: f64) -> f64 {
        let (mut sold, mut paid) = (0.0, 0.0);
        while amount - sold > 1e-9 {
            let price = self.price(s, g);
            let lot = (amount - sold).min(1.0);
            self.settlements[s].stock[g] += lot;
            self.settlements[s].market_cash -= price * lot;
            sold += lot;
            paid += price * lot;
        }
        paid
    }

    /// Workshops adjust to profit, buy inputs, and sell their output.
    fn work(&mut self, s: usize) {
        for w in 0..self.settlements[s].sites.len() {
            let recipe = &self.config.recipes[self.settlements[s].sites[w].recipe];
            let output = self.config.good_index(&recipe.output).unwrap();
            let inputs: Vec<(usize, f64)> = recipe
                .inputs
                .iter()
                .map(|(name, &n)| (self.config.good_index(name).unwrap(), n))
                .collect();
            let capacity = self.config.settlements[s].sites[&recipe.name];

            let cost: f64 = inputs.iter().map(|&(g, n)| self.price(s, g) * n).sum();
            let price = self.price(s, output);
            // Work needs a margin, and stops when the market is overstocked.
            let floor = self.config.goods[output].base_price * 0.3 * self.money_level(s);
            let worth_it = price * 0.9 > cost && price > floor;
            let goal = if worth_it { 1.0 } else { 0.05 };
            let level = self.settlements[s].sites[w].level;
            let level = level + (goal - level).clamp(-0.05, 0.05);

            // Limited by the inputs on the shelf and the cash to buy them.
            let mut units = capacity * level;
            for &(g, n) in &inputs {
                units = units.min(self.settlements[s].stock[g] / n);
            }
            if cost > 0.0 {
                units = units.min(self.settlements[s].sites[w].cash / (cost * 1.1));
            }
            for &(g, n) in &inputs {
                let (got, spent) = self.take(s, g, units * n, f64::MAX);
                self.settlements[s].sites[w].cash -= spent;
                self.totals.used[g] += got;
            }
            let earned = self.give(s, output, units);
            self.totals.made[output] += units;
            let site = &mut self.settlements[s].sites[w];
            site.cash += earned;
            site.level = level;
            site.made = units;
        }
    }

    fn consume(&mut self, s: usize) {
        let cfg = &self.config.settlements[s];
        // Burghers have twice the means of commoners.
        let groups = [
            (f64::from(cfg.burghers), 2.0, self.config.tiers.burgher.clone()),
            (f64::from(cfg.commoners), 1.0, self.config.tiers.commoner.clone()),
        ];
        let total: f64 = groups.iter().map(|g| g.0 * g.1).sum();
        if total == 0.0 {
            return;
        }
        let cash = self.settlements[s].household_cash;
        let (mut meals_wanted, mut meals_eaten) = (0.0, 0.0);
        let (mut goods_wanted, mut goods_got) = (0.0, 0.0);
        for (count, means, tier) in groups {
            let mut budget = (cash * count * means / total).min(self.settlements[s].household_cash);
            let start = budget;

            // Meals first, always from whichever food is cheapest right now.
            let wanted = count * tier.meals;
            let mut eaten = 0.0;
            while wanted - eaten > 1e-6 {
                let cheapest = (0..self.config.goods.len())
                    .filter(|&g| self.config.goods[g].food > 0.0 && self.settlements[s].stock[g] > 1e-6)
                    .min_by(|&a, &b| {
                        let per_meal = |g: usize| self.price(s, g) / self.config.goods[g].food;
                        per_meal(a).total_cmp(&per_meal(b))
                    });
                let Some(g) = cheapest else { break };
                let food = self.config.goods[g].food;
                let (got, spent) = self.take(s, g, ((wanted - eaten) / food).min(2.0), budget);
                if got <= 1e-9 {
                    break;
                }
                budget -= spent;
                eaten += got * food;
                self.totals.eaten[g] += got;
            }
            meals_wanted += wanted;
            meals_eaten += eaten;

            for (name, per_head) in &tier.goods {
                let g = self.config.good_index(name).unwrap();
                let wanted = count * per_head;
                let (got, spent) = self.take(s, g, wanted, budget);
                budget -= spent;
                self.totals.eaten[g] += got;
                goods_wanted += wanted;
                goods_got += got;
            }
            self.settlements[s].household_cash -= start - budget;
        }
        let town = &mut self.settlements[s];
        town.fed = if meals_wanted > 0.0 { meals_eaten / meals_wanted } else { 1.0 };
        town.supplied = if goods_wanted > 0.0 { goods_got / goods_wanted } else { 1.0 };
    }

    /// Workshops and the market pass spare cash back to households.
    fn pay_wages(&mut self, s: usize) {
        let town = &mut self.settlements[s];
        for site in &mut town.sites {
            let spare = (site.cash - WORKSHOP_CASH).max(0.0);
            site.cash -= spare;
            town.household_cash += spare;
        }
        // The market belongs to the town: households share its gains, and help
        // to clear its debts.
        let gap = town.market_cash - MARKET_FLOAT;
        let moved = if gap > 0.0 {
            gap * 0.2
        } else {
            (gap * 0.2).max(-town.household_cash * 0.05)
        };
        town.market_cash -= moved;
        town.household_cash += moved;
    }

    fn act(&mut self, i: usize) {
        match self.traders[i].place {
            Place::Road { from, to, left } => {
                self.pay(i, to, self.config.transport.cost_per_day);
                if left > 1 {
                    self.traders[i].place = Place::Road { from, to, left: left - 1 };
                } else {
                    self.arrive(i, from, to);
                }
            }
            Place::At(here) => {
                // Traders live off their savings too, and spend them locally.
                let comfortable = 2.0 * self.config.traders.starting_cash;
                let treat = (self.traders[i].cash - comfortable).max(0.0) * 0.25;
                self.pay(i, here, treat);
                self.restake(i, here);
                self.decide(i, here);
            }
        }
    }

    /// Moves coins from a trader to a town's households, never below zero.
    fn pay(&mut self, i: usize, town: usize, amount: f64) {
        let paid = amount.min(self.traders[i].cash).max(0.0);
        self.traders[i].cash -= paid;
        self.settlements[town].household_cash += paid;
    }

    /// A trader too poor to travel may be succeeded by a newcomer, staked by
    /// the town's households.
    fn restake(&mut self, i: usize, here: usize) {
        let start = self.config.traders.starting_cash;
        let cash = self.traders[i].cash;
        if cash >= start * 0.2 || self.traders[i].cargo.is_some() || self.rng.unit() >= NEWCOMER {
            return;
        }
        let stake = start - cash;
        if self.settlements[here].household_cash > stake * 10.0 {
            self.settlements[here].household_cash -= stake;
            self.traders[i].cash = start;
            self.traders[i].home = here;
        }
    }

    fn arrive(&mut self, i: usize, from: usize, here: usize) {
        self.traders[i].place = Place::At(here);
        // Share what you saw where you came from, if it is the newest news.
        if self.traders[i].known[from].day > self.gossip[here][from].day {
            self.gossip[here][from] = self.traders[i].known[from].clone();
        }
        if self.traders[i].cargo.is_some() {
            self.sell(i, here);
        }
    }

    fn sell(&mut self, i: usize, here: usize) {
        let Some((g, amount)) = self.traders[i].cargo.take() else { return };
        let earned = self.give(here, g, amount);
        self.traders[i].cash += earned;
        self.pay(i, here, self.config.market.toll * amount);
        self.totals.shipped[g] += amount;
    }

    fn decide(&mut self, i: usize, here: usize) {
        let towns = self.settlements.len();
        let goods = self.config.goods.len();
        let prices: Vec<f64> = (0..goods).map(|g| self.price(here, g)).collect();
        let t = &mut self.traders[i];
        t.known[here] = Report { prices: prices.clone(), day: self.day };
        for other in 0..towns {
            if other != here && self.gossip[here][other].day > t.known[other].day {
                t.known[other] = self.gossip[here][other].clone();
            }
        }
        let days = self.travel_days();
        let trip_cost = f64::from(days) * self.config.transport.cost_per_day;
        let toll = self.config.market.toll;
        let capacity = self.config.transport.capacity;
        let cash = self.traders[i].cash;

        // For each destination and good: what would a full load earn, allowing
        // for what spoils on the way?
        let mut options: Vec<(f64, usize, usize, f64)> = Vec::new();
        for to in (0..towns).filter(|&to| to != here) {
            for g in 0..goods {
                let good = &self.config.goods[g];
                let survive = (1.0 - good.spoil).powi(days as i32);
                let worth = (self.traders[i].known[to].prices[g] * CAUTION - toll) * survive;
                let affordable = (cash - trip_cost).max(0.0) / prices[g];
                let units = (capacity / good.bulk).min(affordable).min(self.settlements[here].stock[g]);
                let profit = (worth - prices[g]) * units - trip_cost;
                if profit > 0.0 {
                    options.push((profit, to, g, worth));
                }
            }
        }

        // Traders differ: the better an option, the likelier it is picked.
        if let Some((_, to, g, worth)) = self.pick(&options) {
            // Fill the packs while each extra lot still looks profitable.
            let room = capacity / self.config.goods[g].bulk;
            let (mut bought, mut spent) = (0.0, 0.0);
            while room - bought > 1e-9 && self.price(here, g) < worth {
                let budget = self.traders[i].cash - trip_cost - spent;
                let (got, cost) = self.take(here, g, (room - bought).min(1.0), budget);
                if got <= 1e-9 {
                    break;
                }
                bought += got;
                spent += cost;
            }
            if bought > 0.0 && worth * bought - spent > trip_cost {
                self.traders[i].cash -= spent;
                self.traders[i].cargo = Some((g, bought));
                self.traders[i].place = Place::Road { from: here, to, left: days };
                return;
            }
            // Not worth it after all: hand the goods back.
            self.settlements[here].stock[g] += bought;
            self.settlements[here].market_cash -= spent;
        }

        // Travel empty if fetching from elsewhere and selling here would pay
        // for both legs.
        let mut fetch: Option<(f64, usize)> = None;
        for from in (0..towns).filter(|&from| from != here) {
            for g in 0..goods {
                let good = &self.config.goods[g];
                let survive = (1.0 - good.spoil).powi(days as i32);
                let there = self.traders[i].known[from].prices[g];
                let units = (capacity / good.bulk).min(cash / there);
                let profit = ((prices[g] - toll) * survive - there) * units - 2.0 * trip_cost;
                if profit > fetch.map_or(0.0, |f| f.0) {
                    fetch = Some((profit, from));
                }
            }
        }
        let home = self.traders[i].home;
        let go = match fetch {
            // Not every trader reacts on the same day.
            Some((_, from)) => (self.rng.unit() < EAGERNESS).then_some(from),
            // Otherwise drift home, and now and then go and see.
            None if home != here && self.rng.unit() < EAGERNESS => Some(home),
            None if self.rng.unit() < CURIOSITY => {
                Some((here + 1 + self.rng.below(towns - 1)) % towns)
            }
            None => None,
        };
        if let Some(to) = go {
            self.traders[i].place = Place::Road { from: here, to, left: days };
        }
    }

    fn pick(&mut self, options: &[(f64, usize, usize, f64)]) -> Option<(f64, usize, usize, f64)> {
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

    fn record(&mut self) {
        let goods = self.config.goods.len();
        let towns = self.settlements.len();
        let mut carried = vec![0.0; goods];
        for (g, amount) in self.traders.iter().filter_map(|t| t.cargo) {
            carried[g] += amount;
        }
        let day = Day {
            price: (0..towns).map(|s| (0..goods).map(|g| self.price(s, g)).collect()).collect(),
            fed: self.settlements.iter().map(|s| s.fed).collect(),
            supplied: self.settlements.iter().map(|s| s.supplied).collect(),
            household_cash: self.settlements.iter().map(|s| s.household_cash).collect(),
            on_road: self.traders.iter().filter(|t| matches!(t.place, Place::Road { .. })).count(),
            carried,
        };
        self.history.push(day);
        if self.history.len() > HISTORY_DAYS {
            self.history.remove(0);
        }
    }
}

/// The stock a market aims to hold: some days of local demand, from households
/// and from workshops that use the good as an input.
fn targets(config: &Config, s: usize) -> Vec<f64> {
    let town = &config.settlements[s];
    let meals = f64::from(town.commoners) * config.tiers.commoner.meals
        + f64::from(town.burghers) * config.tiers.burgher.meals;
    let foods = config.goods.iter().filter(|g| g.food > 0.0).count().max(1) as f64;
    config
        .goods
        .iter()
        .map(|good| {
            let mut daily = if good.food > 0.0 { meals / foods / good.food } else { 0.0 };
            for (count, tier) in [(town.commoners, &config.tiers.commoner), (town.burghers, &config.tiers.burgher)] {
                daily += f64::from(count) * tier.goods.get(&good.name).copied().unwrap_or(0.0);
            }
            for (name, capacity) in &town.sites {
                let recipe = config.recipes.iter().find(|r| &r.name == name).unwrap();
                daily += recipe.inputs.get(&good.name).copied().unwrap_or(0.0) * capacity;
            }
            (daily * STOCK_DAYS).max(MIN_TARGET)
        })
        .collect()
}
