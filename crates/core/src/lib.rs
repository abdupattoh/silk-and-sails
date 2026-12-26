//! Bottom-up trade simulation. One tick is one day.
//!
//! Money: traders hold cash. Everyone else (producers, households, toll
//! collectors, fodder sellers) is not modelled yet and shares one `outside`
//! account. Coins only move between these, so their sum never changes.
//! `outside` going negative means the unmodelled world has paid out on net.

pub mod config;
pub mod rng;

pub use config::Config;
use rng::Rng;

/// Price limits, as multiples of the base price.
const MIN_PRICE: f64 = 0.1;
const MAX_PRICE: f64 = 10.0;
/// Daily chance that an idle trader goes to look at another market anyway.
const CURIOSITY: f64 = 0.01;
/// Daily chance that an idle trader acts on a reason to travel empty.
const EAGERNESS: f64 = 0.2;
const HISTORY_DAYS: usize = 1000;

#[derive(Clone, Debug)]
pub struct Settlement {
    pub stock: f64,
    /// Flows during the last tick, for display.
    pub produced: f64,
    pub consumed: f64,
}

#[derive(Clone, Copy, Debug)]
pub enum Place {
    At(usize),
    Road { from: usize, to: usize, left: u32 },
}

/// What a trader believes a market's price is, and when that was seen.
#[derive(Clone, Copy, Debug)]
pub struct Report {
    pub price: f64,
    pub day: u64,
}

#[derive(Clone, Debug)]
pub struct Trader {
    pub home: usize,
    pub place: Place,
    pub cash: f64,
    pub cargo: f64,
    pub known: [Report; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Day {
    pub price: [f64; 2],
    pub stock: [f64; 2],
    pub carrying: f64,
    pub on_road: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Totals {
    pub produced: f64,
    pub consumed: f64,
    pub deliveries: u64,
}

pub struct World {
    pub config: Config,
    pub day: u64,
    pub settlements: Vec<Settlement>,
    pub traders: Vec<Trader>,
    /// The freshest news each market has heard about each other market.
    pub gossip: [[Report; 2]; 2],
    pub outside: f64,
    pub totals: Totals,
    pub history: Vec<Day>,
    rng: Rng,
}

impl World {
    pub fn new(config: Config) -> World {
        let mut rng = Rng::new(config.seed);
        let settlements: Vec<Settlement> = config
            .settlement
            .iter()
            .map(|s| Settlement { stock: s.target_stock, produced: 0.0, consumed: 0.0 })
            .collect();
        // Everyone starts out believing both markets trade at the base price.
        let unknown = [Report { price: config.good.base_price, day: 0 }; 2];
        let traders = (0..config.traders.count)
            .map(|_| {
                let home = rng.below(2);
                Trader {
                    home,
                    place: Place::At(home),
                    cash: config.traders.starting_cash,
                    cargo: 0.0,
                    known: unknown,
                }
            })
            .collect();
        World {
            day: 0,
            settlements,
            traders,
            gossip: [unknown; 2],
            outside: 0.0,
            totals: Totals::default(),
            history: Vec::new(),
            rng,
            config,
        }
    }

    pub fn price(&self, s: usize) -> f64 {
        self.price_at_stock(s, self.settlements[s].stock)
    }

    fn price_at_stock(&self, s: usize, stock: f64) -> f64 {
        let base = self.config.good.base_price;
        let ratio = self.config.settlement[s].target_stock / stock.max(1e-6);
        base * ratio.powf(self.config.market.price_elasticity).clamp(MIN_PRICE, MAX_PRICE)
    }

    pub fn travel_days(&self) -> u32 {
        let days = self.config.market.road_km / 100.0 * self.config.transport.days_per_100km;
        (days.ceil() as u32).max(1)
    }

    pub fn total_money(&self) -> f64 {
        self.outside + self.traders.iter().map(|t| t.cash).sum::<f64>()
    }

    pub fn goods_in_world(&self) -> f64 {
        self.settlements.iter().map(|s| s.stock).sum::<f64>()
            + self.traders.iter().map(|t| t.cargo).sum::<f64>()
    }

    pub fn step(&mut self) {
        self.day += 1;
        self.produce_and_consume();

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

    /// Producers make more when the price is high; households buy less.
    fn produce_and_consume(&mut self) {
        for s in 0..self.settlements.len() {
            let relative = self.price(s) / self.config.good.base_price;
            let cfg = &self.config.settlement[s];
            let made = cfg.production * relative.sqrt().clamp(0.25, 2.0);
            let wanted = cfg.demand / relative.sqrt().clamp(0.25, 2.0);
            let m = &mut self.settlements[s];
            m.stock += made;
            let eaten = wanted.min(m.stock);
            m.stock -= eaten;
            m.produced = made;
            m.consumed = eaten;
            self.totals.produced += made;
            self.totals.consumed += eaten;
        }
    }

    fn act(&mut self, i: usize) {
        let cost = self.config.transport.cost_per_day;
        match self.traders[i].place {
            Place::Road { from, to, left } => {
                self.pay(i, cost);
                if left > 1 {
                    self.traders[i].place = Place::Road { from, to, left: left - 1 };
                } else {
                    self.arrive(i, to);
                }
            }
            Place::At(here) => self.decide(i, here),
        }
    }

    /// Moves coins from a trader to the outside world, never below zero.
    fn pay(&mut self, i: usize, amount: f64) {
        let paid = amount.min(self.traders[i].cash).max(0.0);
        self.traders[i].cash -= paid;
        self.outside += paid;
    }

    fn arrive(&mut self, i: usize, here: usize) {
        self.traders[i].place = Place::At(here);
        // Share what you saw at the other end, if it is the newest news.
        let there = 1 - here;
        let brought = self.traders[i].known[there];
        if brought.day > self.gossip[here][there].day {
            self.gossip[here][there] = brought;
        }
        if self.traders[i].cargo > 0.0 {
            self.sell(i, here);
            self.totals.deliveries += 1;
        }
    }

    fn sell(&mut self, i: usize, here: usize) {
        let mut left = self.traders[i].cargo;
        while left > 1e-9 {
            let lot = left.min(1.0);
            let price = self.price(here);
            self.settlements[here].stock += lot;
            self.traders[i].cash += price * lot;
            self.outside -= price * lot;
            self.pay(i, self.config.market.toll * lot);
            left -= lot;
        }
        self.traders[i].cargo = 0.0;
    }

    fn decide(&mut self, i: usize, here: usize) {
        let there = 1 - here;
        let local = Report { price: self.price(here), day: self.day };
        let news = self.gossip[here][there];
        let t = &mut self.traders[i];
        t.known[here] = local;
        if news.day > t.known[there].day {
            t.known[there] = news;
        }

        let days = self.travel_days();
        let expected = self.traders[i].known[there].price - self.config.market.toll;
        let trip_cost = days as f64 * self.config.transport.cost_per_day;

        // Fill the packs while each extra lot still looks profitable. Buying
        // lowers local stock, so the price rises against the trader.
        let mut bought = 0.0;
        let mut spent = 0.0;
        while bought < self.config.transport.capacity - 1e-9 {
            let lot = (self.config.transport.capacity - bought).min(1.0);
            let price = self.price(here);
            let affordable = self.traders[i].cash - trip_cost >= price * lot;
            if price >= expected || !affordable || self.settlements[here].stock < lot {
                break;
            }
            self.settlements[here].stock -= lot;
            self.traders[i].cash -= price * lot;
            self.outside += price * lot;
            bought += lot;
            spent += price * lot;
        }

        // Only set out if the whole load covers the journey.
        if bought > 0.0 && expected * bought - spent > trip_cost {
            self.traders[i].cargo = bought;
            self.traders[i].place = Place::Road { from: here, to: there, left: days };
            return;
        }
        if bought > 0.0 {
            // Not worth it: hand the goods back at what was paid.
            self.settlements[here].stock += bought;
            self.traders[i].cash += spent;
            self.outside -= spent;
        }

        // Travel empty if fetching from the other market and selling here
        // would pay for both legs.
        let there_price = self.traders[i].known[there].price;
        let capacity = self.config.transport.capacity;
        let fetch = (local.price - self.config.market.toll - there_price) * capacity > 2.0 * trip_cost;
        // Not every trader reacts on the same day.
        let go_fetch = fetch && self.rng.unit() < EAGERNESS;
        // Otherwise drift home, and now and then go to see how prices stand.
        let go_home = !fetch && self.traders[i].home != here && self.rng.unit() < EAGERNESS;
        if go_fetch || go_home || self.rng.unit() < CURIOSITY {
            self.traders[i].place = Place::Road { from: here, to: there, left: days };
        }
    }

    fn record(&mut self) {
        let day = Day {
            price: [self.price(0), self.price(1)],
            stock: [self.settlements[0].stock, self.settlements[1].stock],
            carrying: self.traders.iter().map(|t| t.cargo).sum(),
            on_road: self.traders.iter().filter(|t| matches!(t.place, Place::Road { .. })).count(),
        };
        self.history.push(day);
        if self.history.len() > HISTORY_DAYS {
            self.history.remove(0);
        }
    }
}
