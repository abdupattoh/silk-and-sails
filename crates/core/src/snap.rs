//! Figures for watching a world over years: who works at what, who holds the
//! coin, who eats and what has been built. Reading them changes nothing.

use serde::{Deserialize, Serialize};
use crate::{World, measures};

/// Days between the figures kept for the charts.
pub const SNAP_DAYS: u64 = 10;
/// Most kept: about 33 years.
const SNAPS: usize = 1200;
/// A town counts as hungry when its recent share of meals is below this.
const HUNGRY: f64 = 0.9;

/// Kinds of work, in the order of `Tally::sectors`.
pub const SECTORS: [&str; 6] = ["farm, herd and fish", "mine, salt and wood", "workshops", "build and carry", "services and posts", "no place"];
/// How well people ate, in the order of `Tally::meals`.
pub const MEALS: [&str; 3] = ["well fed", "pinched", "hungry"];
/// Who holds coin, in the order of `Tally::coin`.
pub const HOLDERS: [&str; 5] = ["workers", "owners", "lords and treasuries", "traders", "markets and workshops"];
/// What has been made and still stands, in the order of `Tally::capital`.
pub const CAPITAL: [&str; 4] = ["goods and tools", "houses", "vehicles", "added and upgraded"];

/// The figures for one town, or for all of them.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Tally {
    pub people: f64,
    /// Workers, by kind of work.
    pub sectors: [f64; 6],
    /// People by the share of their meals they got yesterday.
    pub meals: [f64; 3],
    pub coin: [f64; 5],
    /// Valued at base prices.
    pub capital: [f64; 4],
    /// Meals eaten and other needs met, as people-weighted sums.
    fed: f64,
    supplied: f64,
    pub hungry_towns: u32,
    /// Load that the vehicles of each kind can carry.
    pub fleet: Vec<f64>,
    pub upgrades: u32,
    pub upgrades_possible: u32,
    pub turned_away: u32,
    /// Units traders have delivered since the start, by good. For the whole
    /// world only.
    pub shipped: Vec<f64>,
    /// Load sold over the sea, bought from over it, and carried between our
    /// own towns, since the start. For the whole world only.
    pub exported: f64,
    pub imported: f64,
    pub internal: f64,
    /// Load in the holds of laden traders, and what those holds could take.
    pub hold_used: f64,
    pub hold_room: f64,
    /// Running figures of a town, in the order of `Kept`, then how busy each
    /// kind of workshop is, then the stock of each good.
    pub seen: Vec<f64>,
}

/// Where each figure lies in `Tally::seen`.
#[derive(Clone, Copy)]
pub enum Kept {
    Born,
    Died,
    MovedIn,
    MovedOut,
    Coin,
    Tax,
    Stalls,
    Berths,
    DiedHungry,
    DiedSick,
    DiedElse,
}

/// How many figures `Kept` names.
pub const KEPT: usize = 11;

impl Tally {
    /// Share of meals eaten.
    pub fn fed(&self) -> f64 {
        self.fed / self.people.max(1.0)
    }

    /// Share of other needs met.
    pub fn supplied(&self) -> f64 {
        self.supplied / self.people.max(1.0)
    }

    pub fn real_capital(&self) -> f64 {
        self.capital.iter().sum()
    }

    fn add(&mut self, other: &Tally) {
        fn sum<const N: usize>(to: &mut [f64; N], from: &[f64; N]) {
            to.iter_mut().zip(from).for_each(|(a, b)| *a += b);
        }
        self.people += other.people;
        sum(&mut self.sectors, &other.sectors);
        sum(&mut self.meals, &other.meals);
        sum(&mut self.coin, &other.coin);
        sum(&mut self.capital, &other.capital);
        self.fed += other.fed;
        self.supplied += other.supplied;
        self.hungry_towns += other.hungry_towns;
        self.fleet.resize(other.fleet.len().max(self.fleet.len()), 0.0);
        self.fleet.iter_mut().zip(&other.fleet).for_each(|(a, b)| *a += b);
        self.upgrades += other.upgrades;
        self.upgrades_possible += other.upgrades_possible;
        self.turned_away += other.turned_away;
        self.hold_used += other.hold_used;
        self.hold_room += other.hold_room;
        self.seen.resize(other.seen.len().max(self.seen.len()), 0.0);
        self.seen.iter_mut().zip(&other.seen).for_each(|(a, b)| *a += b);
    }

    /// All of it in a row of numbers, for a file.
    pub(crate) fn row(&self) -> Vec<f64> {
        let mut row = vec![self.people, self.fed, self.supplied, self.exported, self.imported, self.internal, self.hold_used, self.hold_room];
        row.extend([self.hungry_towns, self.upgrades, self.upgrades_possible, self.turned_away].map(f64::from));
        row.extend(self.sectors.iter().chain(&self.meals).chain(&self.coin).chain(&self.capital));
        row.extend(self.fleet.iter().chain(&self.shipped).chain(&self.seen));
        row
    }

    /// Out of such a row, told how long its three lists are.
    pub(crate) fn of_row([fleet, shipped, seen]: [usize; 3], row: &[f64]) -> Option<Tally> {
        let mut rest = row;
        let mut take = |n: usize| {
            let (some, after) = rest.split_at_checked(n)?;
            rest = after;
            Some(some)
        };
        let &[people, fed, supplied, exported, imported, internal, hold_used, hold_room, hungry, upgrades, possible, turned] = take(12)? else { return None };
        Some(Tally {
            people,
            fed,
            supplied,
            exported,
            imported,
            internal,
            hold_used,
            hold_room,
            hungry_towns: hungry as u32,
            upgrades: upgrades as u32,
            upgrades_possible: possible as u32,
            turned_away: turned as u32,
            sectors: take(6)?.try_into().ok()?,
            meals: take(3)?.try_into().ok()?,
            coin: take(5)?.try_into().ok()?,
            capital: take(4)?.try_into().ok()?,
            fleet: take(fleet)?.to_vec(),
            shipped: take(shipped)?.to_vec(),
            seen: take(seen)?.to_vec(),
        })
    }

    /// Halves a sum of two, to stand for both.
    fn halve(&mut self) {
        self.people /= 2.0;
        self.sectors.iter_mut().chain(&mut self.meals).chain(&mut self.coin).chain(&mut self.capital).chain(&mut self.fleet).chain(&mut self.seen).for_each(|x| *x /= 2.0);
        self.fed /= 2.0;
        self.hold_used /= 2.0;
        self.hold_room /= 2.0;
        self.supplied /= 2.0;
        for n in [&mut self.hungry_towns, &mut self.upgrades, &mut self.upgrades_possible, &mut self.turned_away] {
            *n = n.div_ceil(2);
        }
    }
}

/// What is known only of the whole world, to be held against history.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Wide {
    /// Shares of all hands, as `World::hands_by_work` parts them.
    pub work: [f64; 3],
    /// Share of people in towns of `measures::TOWN` and more, and in the largest.
    pub towns: f64,
    pub capital: f64,
    /// Among households only.
    pub coin_gini: f64,
    /// Days of the cheapest food a day's pay buys, owners left out: for those
    /// who work the land, and for all others.
    pub pay: [f64; 2],
}

impl Wide {
    fn of(w: &World, people: f64) -> Wide {
        let work = w.hands_by_work();
        let hands = work.iter().sum::<f64>().max(1.0);
        let places = w.places_of_people(0);
        let head = w.config.scale.as_ref().map_or(100.0, |x| x.people_per_head);
        Wide { work: work.map(|n| n / hands), towns: places.urban, capital: places.largest / head / people.max(1.0), coin_gini: w.household_coin_gini(), pay: w.pay_in_food() }
    }

    fn between(self, later: Wide) -> Wide {
        let half = |a: f64, b: f64| (a + b) / 2.0;
        Wide { work: std::array::from_fn(|i| half(self.work[i], later.work[i])), towns: half(self.towns, later.towns), capital: half(self.capital, later.capital), coin_gini: half(self.coin_gini, later.coin_gini), pay: std::array::from_fn(|i| half(self.pay[i], later.pay[i])) }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Snap {
    pub day: u64,
    /// Everything, the treasury included.
    pub world: Tally,
    /// Traders count with their home town, and lords with their seat.
    pub towns: Vec<Tally>,
    /// Each good's price across our towns: a low tenth, the mean, a high tenth.
    pub price: Vec<[f64; 3]>,
    /// Units made since the start, by kind of workshop.
    pub made_by: Vec<f64>,
    /// Units sold over the sea since the start, by good.
    pub abroad: Vec<f64>,
    pub wide: Wide,
}

impl Snap {
    /// The same without what each town was.
    pub(crate) fn of_all(&self) -> Snap {
        Snap { day: self.day, world: self.world.clone(), towns: Vec::new(), price: self.price.clone(), made_by: self.made_by.clone(), abroad: self.abroad.clone(), wide: self.wide }
    }

    /// One figure for two in a row, dated as the later.
    fn merged(mut self, later: Snap) -> Snap {
        // Towns founded between the two are taken as they came to be.
        for (s, town) in later.towns.into_iter().enumerate() {
            match self.towns.get_mut(s) {
                Some(mine) => {
                    mine.add(&town);
                    mine.halve();
                }
                None => self.towns.push(town),
            }
        }
        self.world.add(&later.world);
        self.world.halve();
        // A running total is not averaged.
        self.world.shipped = later.world.shipped;
        self.world.exported = later.world.exported;
        self.world.imported = later.world.imported;
        self.world.internal = later.world.internal;
        for (mine, theirs) in self.price.iter_mut().zip(later.price) {
            mine.iter_mut().zip(theirs).for_each(|(a, b)| *a = (*a + b) / 2.0);
        }
        // Running totals are not averaged.
        self.made_by = later.made_by;
        self.abroad = later.abroad;
        self.wide = self.wide.between(later.wide);
        self.day = later.day;
        self
    }
}

impl World {
    /// The figures as they stand.
    pub fn snapshot(&self) -> Snap {
        let mut towns: Vec<Tally> = (0..self.settlements.len()).map(|s| self.tally(s)).collect();
        // What merchants have warehoused is the town's wealth too.
        for (s, town) in self.settlements.iter().enumerate() {
            towns[s].coin[4] += town.merchants.cash;
            for (g, &held) in town.merchants.stock.iter().enumerate() {
                towns[s].capital[0] += held * self.config.goods[g].base_price;
            }
        }
        // Goods on their way belong to the town that ordered them, or that
        // sends them over the sea.
        for x in &self.shipments {
            let whose = if self.settlements[x.to].outside.is_some() { x.from } else { x.to };
            towns[whose].capital[0] += x.amount * self.config.goods[x.good].base_price;
            // Set aside for the carriers.
            towns[whose].coin[3] += x.fee;
        }
        for t in &self.traders {
            let town = &mut towns[t.home];
            town.coin[3] += t.cash;
            let transport = &self.config.transports[t.mode];
            town.fleet[t.mode] += transport.capacity;
            town.capital[2] += transport.price;
            town.hold_used += t.freight_bulk();
            if t.carries().is_some() {
                town.hold_room += transport.capacity;
            }
            for (g, amount, _) in t.lots() {
                town.hold_used += amount * self.config.goods[g].bulk;
                town.capital[0] += amount * self.config.goods[g].base_price;
            }
        }
        for lord in &self.lords {
            towns[lord.seat].coin[2] += lord.purse;
        }
        for (tally, town) in towns.iter_mut().zip(&self.settlements) {
            tally.coin[2] += town.treasury;
        }
        let mut world = Tally::default();
        towns.iter().for_each(|t| world.add(t));
        world.coin[2] += self.treasury;
        world.shipped = self.totals.shipped.clone();
        let bulk = |units: &[f64]| units.iter().zip(&self.config.goods).map(|(n, g)| n * g.bulk).sum::<f64>();
        world.exported = bulk(&self.totals.exported);
        world.imported = bulk(&self.totals.imported) + bulk(&self.totals.ordered_abroad);
        // What was delivered and neither went abroad nor came from there.
        world.internal = (bulk(&self.totals.shipped) - world.exported - world.imported).max(0.0);
        let price = (0..self.config.goods.len()).map(|g| self.price_tenths(g)).collect();
        let wide = Wide::of(self, world.people);
        Snap { day: self.day, world, towns, price, made_by: self.made_by.clone(), abroad: self.totals.exported.clone(), wide }
    }

    /// One town's figures as they stand.
    pub fn town_tally(&self, s: usize) -> Tally {
        self.tally(s)
    }

    fn tally(&self, s: usize) -> Tally {
        let town = &self.settlements[s];
        let config = &self.config;
        let mut t = Tally { fleet: vec![0.0; config.transports.len()], ..Tally::default() };
        let people = f64::from(town.population);
        t.people = people;
        t.fed = town.fed * people;
        t.supplied = town.supplied * people;
        t.hungry_towns = u32::from(town.population > 0 && town.comfort < HUNGRY);

        let owners = self.owners(s);
        for (k, group) in town.groups.iter().enumerate() {
            let band = if group.fed >= 0.95 {
                0
            } else if group.fed >= 0.75 {
                1
            } else {
                2
            };
            t.meals[band] += group.people;
            if owners == Some(k) {
                t.coin[1] += group.purse;
                continue;
            }
            let workers = self.workers(s, k);
            if let Some(site) = town.sites.get(k) {
                let sector = measures::branch(&config.recipes[site.recipe]) as usize;
                let placed = workers.min(self.places(s, k));
                t.sectors[sector] += placed;
                t.sectors[5] += workers - placed;
            } else {
                let service = &config.services[k - town.sites.len()];
                let sector = if service.houses.is_some() || service.per_load > 0.0 { 3 } else { 4 };
                t.sectors[sector] += workers;
            }
        }
        // What the household coin does not show as owners' is the workers'.
        t.coin[0] = town.household_cash - t.coin[1];
        t.coin[4] = town.market_cash + town.sites.iter().map(|w| w.cash).sum::<f64>();

        let price = |g: usize| config.goods[g].base_price;
        t.capital[0] = town.stock.iter().enumerate().map(|(g, n)| n * price(g)).sum();
        t.capital[1] = town.houses * config.people.house_cost;
        for site in &town.sites {
            let recipe = &config.recipes[site.recipe];
            if let Some(kit) = &recipe.kit {
                t.capital[0] += site.kit * price(kit.good_id);
            }
            t.upgrades += site.tech() as u32;
            t.upgrades_possible += recipe.upgrades.len() as u32;
        }
        if let Some(plan) = &config.investment {
            let mut built = f64::from(town.added_stalls) * plan.room.stall_cost;
            built += f64::from(town.added_berths) * plan.room.berth_cost;
            built += town.added_space.iter().sum::<f64>() * plan.stores.cost;
            for (w, site) in town.sites.iter().enumerate() {
                let recipe = &config.recipes[site.recipe];
                // Gear is sized to the hands there are, as when it was bought.
                let size = site.capacity.min(self.per_worker(s, site.recipe) * self.workers(s, w)).max(site.capacity * 0.25);
                let base = price(recipe.output_id);
                built += site.added * base * plan.workshops.cost_days;
                built += site.improvements(recipe).map(|u| u.cost_days * base * size).sum::<f64>();
            }
            t.capital[3] = built;
        }
        t.turned_away = town.queued;
        t.seen = vec![f64::from(town.born), f64::from(town.died), f64::from(town.moved_in), f64::from(town.moved_out), town.household_cash, town.levies.iter().sum(), f64::from(town.stalls_used), f64::from(town.berths_used)];
        t.seen.extend(town.deaths_by);
        t.seen.extend((0..config.recipes.len()).map(|r| {
            let alike = || town.sites.iter().filter(move |x| x.recipe == r);
            alike().map(|x| x.level * x.capacity).sum::<f64>() / alike().map(|x| x.capacity).sum::<f64>().max(1e-9)
        }));
        t.seen.extend(&town.stock);
        // What lies in a market abroad is no capital of this land.
        if town.outside.is_some() {
            t.capital = [0.0; 4];
        }
        t
    }

    /// Keeps the figures for the charts.
    pub(crate) fn keep_snap(&mut self) {
        let snap = self.snapshot();
        self.snaps.push_back(snap);
        if self.snaps.len() > SNAPS {
            // Room is made by halving the detail of all that is kept, not by
            // forgetting the oldest years. The opening stays as it was.
            let mut old = std::mem::take(&mut self.snaps).into_iter();
            self.snaps.extend(old.next());
            while let Some(a) = old.next() {
                self.snaps.push_back(match old.next() {
                    Some(b) => a.merged(b),
                    None => a,
                });
            }
            self.snap_days *= 2;
        }
    }
}
