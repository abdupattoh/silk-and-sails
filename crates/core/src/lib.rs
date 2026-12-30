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
//! - Households spend on food first, then other needs. They are born, die and
//!   move to better fed towns.
//! - Traders buy in one market and sell in another. Tolls, upkeep and part of
//!   their savings go to local households.

pub mod config;
pub mod folk;
pub mod guide;
pub mod ledger;
mod crown;
mod hazard;
mod invest;
mod founding;
pub mod log;
pub mod map;
mod outside;
mod people;
mod store;
mod shops;
mod land;
mod merchants;
mod provision;
pub use land::{Farmstead, Holding};
pub use merchants::Merchants;
pub use provision::Shipment;
mod works;
mod kit;
pub mod snap;
mod labour;
mod market;
pub use labour::Group;
/// A world part way through being founded.
pub struct Founding {
    world: World,
    /// The copy being rehearsed, if the pack asks for any days of it.
    trial: Option<Box<World>>,
    day: u64,
    /// Added up over the second half of the rehearsal, town by town.
    people: Vec<Vec<f64>>,
    wanted: Vec<Vec<f64>>,
    levels: Vec<Vec<(f64, f64)>>,
}

impl Founding {
    /// Runs up to so many more days of the rehearsal and returns the share of
    /// it now done, 1 when there is nothing left.
    pub fn rehearse(&mut self, at_most: u64) -> f32 {
        let days = self.world.config.labour.settle_days;
        let Some(trial) = self.trial.as_mut() else { return 1.0 };
        let recipes = self.world.config.recipes.len();
        let services = self.world.config.services.len();
        let until = days.min(self.day.saturating_add(at_most));
        while self.day < until {
            self.day += 1;
            trial.step();
            // The second half, past the first scramble.
            if self.day <= days / 2 {
                continue;
            }
            for s in 0..self.world.settlements.len() {
                let town = &trial.settlements[s];
                let living = f64::from(town.population.max(1));
                for (w, site) in town.sites.iter().enumerate() {
                    self.people[s][site.recipe] += town.groups[w].people;
                    self.levels[s][site.recipe].0 += site.level;
                    self.levels[s][site.recipe].1 += 1.0;
                }
                for i in 0..services {
                    self.people[s][recipes + i] += town.groups[town.sites.len() + i].people;
                }
                self.wanted[s].iter_mut().zip(&town.service_wanted).for_each(|(a, x)| *a += x / living);
            }
        }
        self.day as f32 / days as f32
    }

    /// The world, once the rehearsal is over; any days left are run first.
    pub fn finish(mut self) -> World {
        self.rehearse(u64::MAX);
        let Founding { mut world, trial, people, wanted, levels, .. } = self;
        if let Some(trial) = trial {
            world.take_up(*trial, &people, &wanted, &levels);
        }
        world.first_people = world.settlements.iter().map(|s| s.population).sum();
        world.output = Output { before: world.output_so_far(), since: world.day, ..Output::default() };
        world.keep_snap();
        world
    }
}

impl World {
    /// What the people of a trade are called, and the colour they are shown
    /// in. Trades that make goods come first, in step with `sites`; services
    /// follow.
    pub fn trade(&self, s: usize, w: usize) -> (&str, &str) {
        if let Some(o) = self.config.ownership.as_ref().filter(|_| self.owners(s) == Some(w)) {
            return (&o.owners, "#6b46c1");
        }
        let Some(site) = self.settlements[s].sites.get(w) else {
            let x = &self.config.services[w - self.settlements[s].sites.len()];
            return (&x.workers, &x.color);
        };
        let r = &self.config.recipes[site.recipe];
        let called = if r.workers.is_empty() { &r.name } else { &r.workers };
        (called, &self.config.goods[r.output_id].color)
    }
}
pub mod rng;

pub use config::Config;
use config::Unpaid;
pub use crown::Lord;
pub use hazard::{News, Trouble};
pub use log::Log;
pub use map::{Map, Route, Routes, Terrain};
use std::sync::Arc;
use std::collections::VecDeque;
use rng::Rng;

/// Daily chance that an idle trader goes to look at another market anyway.
pub const CURIOSITY: f64 = 0.01;
/// Share of a remembered price a trader dares to count on.
pub const CAUTION: f64 = 0.85;
/// Daily chance that a ruined trader's place is taken by a newcomer.
pub const NEWCOMER: f64 = 0.05;
/// Daily chance that an idle trader acts on a reason to travel empty.
pub const EAGERNESS: f64 = 0.2;
pub const WORKSHOP_CASH: f64 = 300.0;
/// Days of inputs, at base prices, that a workshop keeps cash for.
pub const INPUT_DAYS: f64 = 3.0;
/// Most of their coin households put into one workshop in a day.
pub const INVESTMENT: f64 = 0.02;
pub const HOUSEHOLD_CASH_PER_HEAD: f64 = 80.0;
const HISTORY_DAYS: usize = 1000;
/// Daily chance that a trader in town thinks about a different vehicle.
pub const RETHINK: f64 = 0.03;
/// How much better another vehicle must look before changing.
pub const SWITCH_GAIN: f64 = 1.3;
/// Part of the price got back for an old vehicle.
pub const RESALE: f64 = 0.5;
/// Days without a paying load before any better vehicle will do.
pub const PATIENCE: u64 = 60;

#[derive(Clone, Debug)]
pub struct Site {
    pub recipe: usize,
    /// Most it can make in a day.
    pub capacity: f64,
    /// Share of capacity in use. Follows profit, slowly.
    pub level: f64,
    pub cash: f64,
    /// Output of the last day.
    pub made: f64,
    /// Tools held by the workshop.
    pub kit: f64,
    /// What land and people allowed when the size was last set.
    natural: f64,
    /// Part of the capacity that owners have paid to add.
    pub added: f64,
    /// How far along each of the recipe's upgrades is, from 0 to 1, in the
    /// recipe's order. Those not begun may be left out.
    pub(crate) gear: Vec<f64>,
    /// Inputs laid by, in the recipe's order, and output held back.
    pub(crate) larder: Vec<f64>,
    pub unsold: f64,
    /// Coin the market still owes for goods taken on consignment.
    pub owed: f64,
}

impl Site {
    /// Whether an upgrade is finished, by its place in the recipe's list.
    pub fn has(&self, upgrade: usize) -> bool {
        self.gear.get(upgrade).is_some_and(|&x| x >= 1.0)
    }

    /// Upgrades finished.
    pub fn tech(&self) -> usize {
        self.gear.iter().filter(|&&x| x >= 1.0).count()
    }

    /// The upgrades finished, of the recipe this workshop follows.
    pub fn improvements<'a>(&'a self, recipe: &'a config::Recipe) -> impl Iterator<Item = &'a config::Upgrade> {
        recipe.upgrades.iter().enumerate().filter(|(i, _)| self.has(*i)).map(|x| x.1)
    }

    /// Moves a share of this workshop's money and goods to another.
    pub(crate) fn halve(&mut self) {
        for x in [&mut self.capacity, &mut self.natural, &mut self.added, &mut self.cash, &mut self.kit, &mut self.made, &mut self.unsold, &mut self.owed] {
            *x /= 2.0;
        }
        self.larder.iter_mut().for_each(|x| *x /= 2.0);
    }

    pub(crate) fn absorb(&mut self, other: Site) {
        self.capacity += other.capacity;
        self.natural += other.natural;
        self.added += other.added;
        self.cash += other.cash;
        self.kit += other.kit;
        self.made += other.made;
        self.unsold += other.unsold;
        self.owed += other.owed;
        // Each may have paid for what the other has not.
        self.gear.resize(self.gear.len().max(other.gear.len()), 0.0);
        self.gear.iter_mut().zip(other.gear).for_each(|(a, b)| *a = a.max(b));
        self.larder.resize(self.larder.len().max(other.larder.len()), 0.0);
        self.larder.iter_mut().zip(other.larder).for_each(|(a, b)| *a += b);
    }
}

#[derive(Clone, Debug)]
pub struct Settlement {
    /// Deaths since the start by cause: hunger, sickness and calamity, the rest.
    pub deaths_by: [f64; 3],
    /// Which of the pack's outside markets this stands for. Nobody lives there.
    pub outside: Option<usize>,
    pub name: String,
    /// Map tile it stands on.
    pub tile: usize,
    pub population: u32,
    /// Population at the start; none for towns founded later.
    pub founders: u32,
    /// How many people `opening_money` was for.
    reference_people: u32,
    /// Day it was founded; 0 for the first towns.
    pub founded: u64,
    /// Recent share of meals eaten: what a town is known for.
    pub comfort: f64,
    /// Roofs standing, lived in or not.
    pub houses: f64,
    /// Coin paid in tax and received as relief since the start.
    pub tax_paid: f64,
    pub relief_got: f64,
    /// Of the tax paid, what went to the town, its lord and the realm.
    pub levies: [f64; 3],
    /// Units taken from the ground so far, by recipe.
    pub dug: Vec<f64>,
    /// How far each of the pack's works is built, from 0 to 1.
    pub works: Vec<f64>,
    /// The town's own purse, from its rate, spent on its public posts.
    pub treasury: f64,
    /// People since the start.
    pub born: u32,
    pub died: u32,
    pub moved_in: u32,
    pub moved_out: u32,
    /// Traders coming in a day, by land and by water, over about a month.
    pub arrivals: [f64; 2],
    birth_due: f64,
    death_due: f64,
    pub stock: Vec<f64>,
    /// Stock at which the price equals the base price.
    pub target: Vec<f64>,
    /// What warehouses can hold beyond that without the price falling.
    pub held: Vec<f64>,
    pub merchants: Merchants,
    /// Room in each kind of store, in load units.
    pub space: Vec<f64>,
    /// What is used here in a day, per good.
    pub daily: Vec<f64>,
    /// Goods someone here consumes or works with, and goods made here.
    pub used: Vec<bool>,
    pub made_here: Vec<bool>,
    /// What traders have taken out, today and a day on average, and which goods
    /// are in demand only for that. Empty unless `offtake_days` is set.
    taken: Vec<f64>,
    offtake: Vec<f64>,
    abroad_only: Vec<bool>,
    /// Coins the town held at the start.
    pub opening_money: f64,
    pub market_float: f64,
    pub market_cash: f64,
    pub household_cash: f64,
    /// The households by trade: one group for each of `sites`, then one for
    /// each service.
    pub groups: Vec<Group>,
    /// Servings of each service wanted in a day, smoothed over about a month,
    /// and those given on the last day.
    pub service_wanted: Vec<f64>,
    pub served: Vec<f64>,
    /// Load units taken in or out since the day began.
    pub loads: f64,
    /// Share of the upkeep its houses needed that they got on the last day.
    pub upkept: f64,
    /// Share of meals eaten from each good, smoothed over recent weeks.
    pub taste: Vec<f64>,
    pub sites: Vec<Site>,
    /// Loads the market and the harbour can handle in a day.
    pub stalls: u32,
    pub berths: u32,
    /// Stalls and berths the town's size last called for.
    pub(crate) laid_out: (u32, u32),
    pub stalls_used: u32,
    pub berths_used: u32,
    /// Traders turned away since the owners last looked.
    pub(crate) turned_from_stalls: u32,
    pub(crate) turned_from_berths: u32,
    /// What owners have paid to add, and the coin they have put in.
    pub added_stalls: u32,
    pub added_berths: u32,
    pub added_space: Vec<f64>,
    pub invested: f64,
    /// Traders turned away for lack of room on the last day.
    pub queued: u32,
    /// Has water a boat can tie up on.
    pub harbour: bool,
    /// Share of meals eaten, and of other needs met, on the last day.
    pub fed: f64,
    pub supplied: f64,
    /// Meals missed on the last day because no food was on sale, or because
    /// households could not pay.
    pub missed_no_food: f64,
    pub missed_no_money: f64,
}

impl Settlement {
    /// Nothing anywhere: the start for a town made up of little.
    fn empty() -> Settlement {
        Settlement {
            outside: None,
            name: String::new(),
            tile: 0,
            population: 0,
            founders: 0,
            reference_people: 0,
            founded: 0,
            comfort: 0.0,
            houses: 0.0,
            tax_paid: 0.0,
            relief_got: 0.0,
            levies: [0.0; 3],
            dug: Vec::new(),
            works: Vec::new(),
            treasury: 0.0,
            deaths_by: [0.0; 3],
            born: 0,
            died: 0,
            moved_in: 0,
            moved_out: 0,
            arrivals: [0.0; 2],
            birth_due: 0.0,
            death_due: 0.0,
            stock: Vec::new(),
            target: Vec::new(),
            held: Vec::new(),
            merchants: Merchants::default(),
            space: Vec::new(),
            daily: Vec::new(),
            used: Vec::new(),
            made_here: Vec::new(),
            taken: Vec::new(),
            offtake: Vec::new(),
            abroad_only: Vec::new(),
            opening_money: 0.0,
            market_float: 0.0,
            market_cash: 0.0,
            household_cash: 0.0,
            groups: Vec::new(),
            service_wanted: Vec::new(),
            served: Vec::new(),
            loads: 0.0,
            upkept: 0.0,
            taste: Vec::new(),
            sites: Vec::new(),
            stalls: 0,
            berths: 0,
            laid_out: (0, 0),
            stalls_used: 0,
            berths_used: 0,
            turned_from_stalls: 0,
            turned_from_berths: 0,
            added_stalls: 0,
            added_berths: 0,
            added_space: Vec::new(),
            invested: 0.0,
            queued: 0,
            harbour: false,
            fed: 0.0,
            supplied: 0.0,
            missed_no_food: 0.0,
            missed_no_money: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Place {
    At(usize),
    Road { from: usize, to: usize, left: u32 },
}

/// Figures that trading cannot change, worked out once for all the traders:
/// their turns move goods and coin, but no workshop's cash and nobody's post.
#[derive(Clone)]
struct Quiet {
    sites_cash: Vec<f64>,
    unguarded: Vec<f64>,
    patrols: Vec<f64>,
}

/// A market's prices as they were seen on one day.
#[derive(Clone, Debug)]
pub struct Report {
    // Shared, so that passing news on copies nothing.
    pub prices: Arc<[f64]>,
    /// What the market held. Empty if never heard.
    pub stocks: Arc<[f64]>,
    pub day: u64,
}

#[derive(Clone, Debug)]
pub struct Trader {
    pub home: usize,
    /// Which transport in the pack they own.
    pub mode: usize,
    pub place: Place,
    pub cash: f64,
    /// Day they last set out with goods, or changed vehicle.
    pub busy: u64,
    /// Good carried and how much of it.
    pub cargo: Option<(usize, f64)>,
    /// What a unit of the load cost.
    pub(crate) paid: f64,
    /// Further goods in a mixed cargo: good, amount and what a unit cost.
    /// Empty whenever `cargo` is.
    pub(crate) extra: Vec<(usize, f64, f64)>,
    /// Bulk still to be loaded or unloaded, while they wait where they are.
    pub handling: f64,
    /// Where they will set out for once loaded.
    pub(crate) bound: Option<usize>,
    /// The towns this trader works among, and what they last heard of each.
    /// A short list keeps the cost per trader flat as the world grows.
    pub known: Vec<(usize, Report)>,
    /// Has given up the trade. The place is kept, so that the others keep
    /// their numbers, and is the next newcomer's.
    pub retired: bool,
    /// Coin, load and vehicle when last judged, the day of that, and what has
    /// been spent on themselves since.
    pub(crate) mark: f64,
    pub(crate) marked: u64,
    pub(crate) spent: f64,
}

impl Trader {
    /// What a unit of the load cost.
    pub fn paid(&self) -> f64 {
        self.paid
    }

    /// Every good carried: which, how much and what a unit cost.
    pub fn shown(&self) -> impl Iterator<Item = (usize, f64, f64)> + '_ {
        self.lots()
    }

    pub fn lots(&self) -> impl Iterator<Item = (usize, f64, f64)> + '_ {
        self.cargo.into_iter().map(|(g, n)| (g, n, self.paid)).chain(self.extra.iter().copied())
    }


    fn recall(&self, town: usize) -> Option<&Report> {
        self.known.iter().find(|k| k.0 == town).map(|k| &k.1)
    }
}

/// A day's prices for every settlement and good, kept in one run of memory.
#[derive(Clone, Debug, PartialEq)]
pub struct Prices {
    flat: Vec<f64>,
    goods: usize,
}

impl Prices {
    /// One settlement's prices, by good.
    pub fn get(&self, s: usize) -> Option<&[f64]> {
        self.flat.get(s * self.goods..(s + 1) * self.goods)
    }

    /// Settlement by settlement.
    pub fn iter(&self) -> std::slice::ChunksExact<'_, f64> {
        self.flat.chunks_exact(self.goods)
    }

    /// How many settlements there were.
    pub fn towns(&self) -> usize {
        self.flat.len() / self.goods
    }
}

#[derive(Clone, Debug)]
pub struct Day {
    pub price: Prices,
    pub fed: Vec<f64>,
    pub supplied: Vec<f64>,
    pub population: Vec<u32>,
    /// Household cash per settlement.
    pub household_cash: Vec<f64>,
    pub on_road: usize,
    pub queued: u32,
    /// Traders owning each kind of transport.
    pub fleet: Vec<usize>,
    /// Units on the road, per good.
    pub carried: Vec<f64>,
}

/// Something a trader did in a town.
#[derive(Clone, Copy, Debug)]
pub enum Move {
    Arrived { town: usize, trader: usize },
    Unloaded { town: usize, trader: usize, good: usize, amount: f64 },
    /// Food a town had ordered has landed.
    Delivered { town: usize, from: usize, good: usize, amount: f64 },
    Loaded { town: usize, trader: usize, good: usize, amount: f64 },
    /// No stall or berth was free for them today.
    Queued { town: usize, trader: usize },
    /// A trader has set out, loaded or not.
    Departed { town: usize, trader: usize },
}

impl Move {
    pub fn town(&self) -> usize {
        match *self {
            Move::Arrived { town, .. }
            | Move::Unloaded { town, .. }
            | Move::Loaded { town, .. }
            | Move::Delivered { town, .. }
            | Move::Queued { town, .. }
            | Move::Departed { town, .. } => town,
        }
    }
}

/// Running totals per good.
#[derive(Clone, Debug)]
pub struct Totals {
    pub made: Vec<f64>,
    pub used: Vec<f64>,
    pub eaten: Vec<f64>,
    /// Everyday goods households wanted, the usual amount of them, and what
    /// they went without: with the goods on the stall and no coin, or with
    /// none to be had. Only counted, never acted on.
    pub wanted_goods: Vec<f64>,
    /// Coin households have spent on each good, and on services: those who work,
    /// then owners. Food of their own growing is counted at the market's price.
    pub spent: [Vec<f64>; 2],
    pub spent_services: [f64; 2],
    pub short_no_coin: Vec<f64>,
    pub short_no_stock: Vec<f64>,
    pub spoiled: Vec<f64>,
    /// Part of `used` that workshops turned into something else, and part of
    /// `made` that is the doing of markets over the sea.
    pub worked_up: Vec<f64>,
    pub made_abroad: Vec<f64>,
    pub shipped: Vec<f64>,
    /// Sold to and bought from the markets over the sea.
    pub exported: Vec<f64>,
    pub imported: Vec<f64>,
    /// Part of `shipped` that was ordered from over the sea.
    pub ordered_abroad: Vec<f64>,
    /// Taken by bandits or destroyed by misfortune.
    pub lost: Vec<f64>,
    /// Part of `eaten` that went to lords.
    pub lordly: Vec<f64>,
    /// Coin struck since the world began.
    pub minted: f64,
}

/// What the world makes in a year at usual prices, net of what is worked up and
/// what rots: in its first year, and lately, smoothed over about five.
#[derive(Clone, Copy, Default)]
struct Output {
    first: f64,
    lately: f64,
    /// The running total when this year began, and the day it did.
    before: f64,
    since: u64,
}

#[derive(Clone)]
pub struct World {
    pub config: Config,
    /// Units made since the start, by kind of workshop.
    pub made_by: Vec<f64>,
    pub map: Map,
    /// One table of routes per transport.
    pub routes: Vec<Routes>,
    /// beats[mode][town]: the towns a trader based there would work among.
    beats: Vec<Vec<Vec<usize>>>,
    pub day: u64,
    pub settlements: Vec<Settlement>,
    pub traders: Vec<Trader>,
    /// gossip[a][b] is the freshest news market `a` has of market `b`.
    pub gossip: Vec<Vec<Report>>,
    pub totals: Totals,
    /// Who came, unloaded and loaded on the last day, for watching.
    pub moves: Vec<Move>,
    pub history: VecDeque<Day>,
    /// Figures kept every `snap_days`, for the long view.
    pub snaps: VecDeque<snap::Snap>,
    /// Days between them: `snap::SNAP_DAYS` at first, doubled as years pile up.
    pub snap_days: u64,
    /// The order traders act in, kept to be filled again each day.
    order: Vec<usize>,
    /// Sampled tables for analysis, when switched on.
    pub log: Option<Log>,
    /// Coin collected and not yet spent.
    pub treasury: f64,
    pub lords: Vec<Lord>,
    pub troubles: Vec<Trouble>,
    /// The first and last day of every war so far, for the charts.
    pub wars: Vec<[u64; 2]>,
    /// Until when a town that has had a catching sickness is spared it.
    spared: std::collections::BTreeMap<(usize, usize), u64>,
    /// People at the start, against which more coin is struck.
    first_people: u32,
    output: Output,
    /// Set only while the traders act.
    quiet: Option<Quiet>,
    /// Food ordered by the large towns and not yet arrived.
    pub shipments: Vec<Shipment>,
    /// What each town's land yields it.
    pub holdings: Vec<Holding>,
    /// Days from each tile to the town that holds it.
    tile_days: Vec<f64>,
    pub news: Vec<News>,
    pub robberies: u32,
    rng: Rng,
    /// A separate stream, so that switching troubles off changes nothing else.
    luck: u64,
}

const NAMES: [&str; 48] = [
    "Ackerfeld", "Steinhafen", "Eichdorf", "Salzwedel", "Wollbach", "Fischau", "Bergheim",
    "Lindenau", "Rabenfurt", "Kornmarkt", "Osterholm", "Weidenthal", "Hohenried", "Brackwede",
    "Sandwik", "Dornburg", "Aalborn", "Muehlrade", "Falkenau", "Grauwerder", "Birkfeld",
    "Hafsted", "Roggenburg", "Tannroda",
    "Altmark", "Birkenau", "Dorfen", "Erlbach", "Fichtel", "Gruenau", "Haselund", "Ilsede", "Jarsund", "Kalkberg", "Lohfeld", "Marienau", "Nordwik", "Oster", "Pinneby", "Quellgrund", "Rothenkamp", "Sturmey", "Torvig", "Uhlenbrook", "Varelsand", "Windheim", "Zarrentin", "Ebbsand",
];

fn name(own: &[String], s: usize) -> String {
    let own = own.get(s).map(String::as_str);
    own.or_else(|| NAMES.get(s).copied()).map_or_else(|| format!("Town {}", s + 1), str::to_string)
}

/// For each transport, the nearest towns to each town, itself first: the round
/// a trader based there would work.
fn beats(routes: &[Routes], towns: usize, known: usize, abroad: &[usize]) -> Vec<Vec<Vec<usize>>> {
    routes
        .iter()
        .map(|table| {
            (0..towns)
                .map(|home| {
                    let mut near: Vec<(u32, usize)> = (0..towns)
                        .filter(|&to| to != home)
                        .filter_map(|to| table.get(home, to).map(|r| (r.days, to)))
                        .collect();
                    near.sort_unstable();
                    let mut beat: Vec<usize> = std::iter::once(home).chain(near.iter().map(|n| n.1)).take(known).collect();
                    for &o in abroad {
                        if o != home && table.get(home, o).is_some() && !beat.contains(&o) {
                            beat.push(o);
                        }
                    }
                    beat
                })
                .collect()
        })
        .collect()
}

/// The most one industry in a town can be, given its land and people.
/// Market stalls and harbour berths that a town of this size calls for.
fn room_for_people(config: &Config, population: u32) -> (u32, u32) {
    let m = &config.market;
    (
        (population / m.people_per_stall).max(m.min_stalls),
        (population / m.people_per_berth).max(m.min_berths),
    )
}

fn limit(config: &Config, land: &[f64], recipe: usize, population: u32) -> f64 {
    let land = land[recipe];
    let recipe = &config.recipes[recipe];
    let workers = recipe.per_head * f64::from(population);
    if recipe.land.is_empty() {
        workers
    } else {
        workers.min(land)
    }
}

/// The industries a town starts with.
fn industries(config: &Config, land: &[f64], population: u32, year: i64) -> Vec<(usize, f64)> {
    (0..config.recipes.len())
        .filter_map(|r| {
            let recipe = &config.recipes[r];
            let guild = if recipe.land.is_empty() && config.goods[recipe.output_id].food == 0.0 { config.policies.bannmeile_people } else { 0 };
            if population < recipe.min_people.max(guild) || year < recipe.from_year {
                return None;
            }
            let capacity = limit(config, land, r, population);
            // Too small to be worth anyone's time.
            (capacity >= 1.0).then_some((r, capacity))
        })
        .collect()
}

impl World {
    pub fn new(config: Config) -> World {
        let mut founding = World::found(config);
        while founding.rehearse(u64::MAX) < 1.0 {}
        founding.finish()
    }

    /// Begins a world whose rehearsal can be run a little at a time, so that a
    /// page can show how far it has got.
    pub fn found(config: Config) -> Founding {
        let world = World::opening(config);
        let days = world.config.labour.settle_days;
        let towns = world.settlements.len();
        // A plague or war in the rehearsal would warp the shares it settles.
        let trial = (days > 0).then(|| {
            let mut calm = world.config.clone();
            calm.events.clear();
            Box::new(World::opening(calm))
        });
        // A trade's workshops are taken together, as the copy may have opened
        // more of them. Services follow, counted from the first.
        let recipes = world.config.recipes.len();
        let services = world.config.services.len();
        Founding {
            trial,
            day: 0,
            people: vec![vec![0.0; recipes + services]; towns],
            wanted: vec![vec![0.0; services]; towns],
            levels: vec![vec![(0.0, 0.0); recipes]; towns],
            world,
        }
    }

    /// Takes the share of each trade, how hard each workshop works and what
    /// services are asked for from the copy that was run. Nothing else moves.
    fn take_up(&mut self, trial: World, people: &[Vec<f64>], wanted: &[Vec<f64>], levels: &[Vec<(f64, f64)>]) {
        let days = self.config.labour.settle_days;
        let towns = self.settlements.len();
        let recipes = self.config.recipes.len();
        let counted = (days - days / 2) as f64;
        for s in 0..towns {
            let workers = self.owners(s).unwrap_or(self.settlements[s].groups.len());
            let sites = self.settlements[s].sites.len();
            // What each group takes of its trade goes by the room it has.
            let want: Vec<f64> = (0..workers)
                .map(|k| {
                    if k < sites {
                        let recipe = self.settlements[s].sites[k].recipe;
                        let room: f64 = self.alike(s, k).map(|x| x.capacity).sum();
                        people[s][recipe] * self.settlements[s].sites[k].capacity / room.max(1e-9)
                    } else {
                        people[s][recipes + k - sites]
                    }
                })
                .collect();
            let seen: f64 = want.iter().sum();
            let town = &mut self.settlements[s];
            // A town that died out in rehearsal keeps the paper figures.
            if seen <= 0.0 {
                continue;
            }
            let (heads, coin) = town.groups[..workers].iter().fold((0.0, 0.0), |a, g| (a.0 + g.people, a.1 + g.purse));
            for (group, &n) in town.groups[..workers].iter_mut().zip(&want) {
                group.people = heads * n / seen;
                group.purse = coin * n / seen;
            }
            for site in &mut town.sites {
                let (sum, n) = levels[s][site.recipe];
                if n > 0.0 {
                    site.level = sum / n;
                }
            }
            let living = f64::from(town.population);
            town.service_wanted.iter_mut().zip(&wanted[s]).for_each(|(a, &x)| *a = x / counted * living);
        }
        self.take_fleet(&trial);
        self.inherit(trial);
        // Tools for the hands there now are.
        if self.config.recipes.iter().any(|r| r.kit.is_some()) {
            self.equip();
            for s in 0..towns {
                self.retarget(s);
            }
        }
    }

    /// The world as laid out on paper, before any rehearsal.
    fn opening(config: Config) -> World {
        let mut rng = Rng::new(config.seed);
        let map = Map::generate(config.map.width, config.map.height, &config.map.terrain, &mut rng);
        let mut sites = map.sites(&config, &mut rng);
        let at_home = sites.len();
        // Ports go to the sites with most water, then the rest as they come.
        let mut rank_of: Vec<Option<usize>> = vec![None; at_home];
        if !config.map.ranks.is_empty() {
            let mut left: Vec<usize> = sites.clone();
            // A ship needs the sea at the town's side, and a barge the river.
            let beside = |tile: usize, ground| map.neighbours(tile).any(|j| map.at(j) == ground);
            let water = |tile: usize| {
                usize::from(beside(tile, map::Terrain::Sea)) * 200
                    + usize::from(beside(tile, map::Terrain::River)) * 40
                    + map.around(tile).filter(|&t| t == map::Terrain::Sea).count() * 2
                    + map.around(tile).filter(|&t| t == map::Terrain::River).count()
                    // Where shores are farmed, a great town wants fields by its
                    // harbour, not only water and rock.
                    + if config.map.terrain.cleared_shores {
                        map.around(tile).filter(|&t| t == map::Terrain::Fertile).count() * 8
                    } else {
                        0
                    }
            };
            let mut ordered = Vec::with_capacity(at_home);
            rank_of.clear();
            for (k, rank) in config.map.ranks.iter().enumerate() {
                if rank.port {
                    // Stable, so that equal shores keep the order of appeal.
                    left.sort_by_key(|&tile| std::cmp::Reverse(water(tile)));
                }
                let take = rank.count.min(left.len());
                ordered.extend(left.drain(..take));
                rank_of.extend(std::iter::repeat_n(Some(k), take));
            }
            // Any sites the ranks do not cover are sized as without ranks.
            rank_of.resize(ordered.len() + left.len(), None);
            ordered.append(&mut left);
            sites = ordered;
        }
        let at_home = sites.len();
        sites.extend(outside::harbours(&map, config.outside.len()));
        let away: Vec<u32> = (0..sites.len())
            .map(|s| if s < at_home { 0 } else { config.outside[s - at_home].days_away })
            .collect();
        let routes: Vec<Routes> = config
            .transports
            .iter()
            .map(|t| Routes::new(&map, &sites, t, &config.roads, config.map.km_per_tile).farther(&away))
            .collect();
        let goods = config.goods.len();
        let towns = sites.len();
        // Who holds which land does not wait on how many live there.
        let (plots, _) = land::share(&config, &map, &sites[..at_home].iter().map(|&tile| (tile, 1)).collect::<Vec<_>>());
        let [smallest, largest] = config.map.population;
        let settlements: Vec<Settlement> = sites[..at_home]
            .iter()
            .enumerate()
            .map(|(s, &tile)| {
                // Sites come best first, and better sites start out bigger.
                let rank = s as f64 / (at_home - 1).max(1) as f64;
                let jitter = 0.7 + 0.6 * rng.unit();
                let size = f64::from(largest) - rank * f64::from(largest - smallest);
                let population = match rank_of[s].map(|k| config.map.ranks[k].population) {
                    Some([low, high]) => low + (f64::from(high - low) * (jitter - 0.7) / 0.6).round() as u32,
                    None => (size * jitter).clamp(smallest.into(), largest.into()) as u32,
                };
                let works = shops::divide(&config, industries(&config, &plots[s].land, population, config.scenery.year));
                let target = targets(&config, population, &works);
                let households = config.market.household_coin_per_head * f64::from(population);
                let reserves: Vec<f64> = works.iter().map(|&(r, c)| reserve(&config, r, c)).collect();
                let float = config.market.market_coin_per_head * f64::from(population);
                Settlement {
                    outside: None,
                    name: name(&config.map.names, s),
                    tile,
                    population,
                    founders: population,
                    reference_people: population,
                    founded: 0,
                    comfort: 1.0,
                    houses: (f64::from(population) / config.people.house_size).ceil(),
                    tax_paid: 0.0,
                    relief_got: 0.0,
                    levies: [0.0; 3],
                    treasury: 0.0,
                    deaths_by: [0.0; 3],
                    born: 0,
                    died: 0,
                    moved_in: 0,
                    moved_out: 0,
                    arrivals: [0.0; 2],
                    birth_due: 0.0,
                    death_due: 0.0,
                    opening_money: float + households + reserves.iter().sum::<f64>(),
                    stock: target.clone(),
                    held: vec![0.0; target.len()],
                    merchants: Merchants::default(),
                    target,
                    space: config.stores.iter().map(|k| k.room(population)).collect(),
                    daily: vec![0.0; config.goods.len()],
                    used: vec![true; config.goods.len()],
                    made_here: vec![true; config.goods.len()],
                    taken: Vec::new(),
                    offtake: Vec::new(),
                    abroad_only: Vec::new(),
                    market_float: float,
                    market_cash: float,
                    household_cash: households,
                    groups: Vec::new(),
                    service_wanted: Vec::new(),
                    served: Vec::new(),
                    loads: 0.0,
                    upkept: 1.0,
                    taste: Vec::new(),
                    sites: works
                        .iter()
                        .zip(&reserves)
                        .map(|(&(recipe, capacity), &cash)| Site {
                            recipe,
                            capacity,
                            level: 0.5,
                            cash,
                            made: 0.0,
                            kit: 0.0,
                            natural: capacity,
                            added: 0.0,
                            gear: Vec::new(),
                            larder: Vec::new(),
                            unsold: 0.0,
                            owed: 0.0,
                        })
                        .collect(),
                    stalls: room_for_people(&config, population).0,
                    berths: room_for_people(&config, population).1,
                    laid_out: room_for_people(&config, population),
                    dug: vec![0.0; config.recipes.len()],
                    works: vec![0.0; config.works.len()],
                    stalls_used: 0,
                    berths_used: 0,
                    turned_from_stalls: 0,
                    turned_from_berths: 0,
                    added_stalls: 0,
                    added_berths: 0,
                    added_space: vec![0.0; config.stores.len()],
                    invested: 0.0,
                    queued: 0,
                    harbour: false,
                    fed: 1.0,
                    supplied: 1.0,
                    missed_no_food: 0.0,
                    missed_no_money: 0.0,
                }
            })
            .collect();
        // Everyone starts out believing all markets trade at base prices.
        let base = Report { prices: config.goods.iter().map(|g| g.base_price).collect(), stocks: Vec::new().into(), day: 0 };
        let abroad: Vec<usize> = (at_home..towns).collect();
        let beats = beats(&routes, towns, config.traders.markets_known, &abroad);
        let traders = (0..config.traders.count)
            .map(|_| {
                // The vehicle first, then a home it can be used from, or every
                // ship drawn by an inland town would become a mule.
                let mut mark = rng.unit();
                let mode = config
                    .transports
                    .iter()
                    .position(|t| {
                        mark -= t.share;
                        mark < 0.0
                    })
                    .filter(|&m| (0..towns).any(|s| !beats[m][s].is_empty()))
                    .unwrap_or(0);
                // Bigger towns breed more traders.
                let able = |s: usize| !beats[mode][s].is_empty();
                let all: u32 = settlements.iter().enumerate().filter(|x| able(x.0)).map(|x| x.1.population).sum();
                let mut mark = rng.below(all.max(1) as usize) as u32;
                let home = settlements
                    .iter()
                    .enumerate()
                    .filter(|x| able(x.0))
                    .find(|x| {
                        let here = mark < x.1.population;
                        mark = mark.wrapping_sub(x.1.population);
                        here
                    })
                    .map_or(0, |x| x.0);
                // A bigger vehicle comes with the capital to fill it.
                let capital = config.transports[mode].capacity * config.traders.capital_per_load;
                Trader {
                    home,
                    mode,
                    place: Place::At(home),
                    cash: config.traders.starting_cash.max(capital),
                    cargo: None,
                    paid: 0.0,
                    extra: Vec::new(),
                                        handling: 0.0,
                    bound: None,
                    busy: 0,
                    known: beats[mode][home].iter().map(|&t| (t, base.clone())).collect(),
                    retired: false,
                    mark: config.traders.starting_cash.max(capital) + config.transports[mode].price,
                    marked: 0,
                    spent: 0.0,
                }
            })
            .collect();
        let mut settlements = settlements;
        for (s, town) in settlements.iter_mut().enumerate() {
            town.harbour = config.transports.iter().enumerate().any(|(m, t)| {
                t.quay && (0..towns).any(|to| routes[m].get(s, to).is_some())
            });
        }
        let zero = vec![0.0; goods];
        let luck = config.luck_seed.unwrap_or(config.seed) ^ 0x0051_1c0f_ba7d;
        let mut world = World {
            treasury: 0.0,
            lords: Vec::new(),
            troubles: Vec::new(),
            wars: Vec::new(),
            spared: Default::default(),
            quiet: None,
            first_people: 0,
            output: Output::default(),
            shipments: Vec::new(),
            holdings: Vec::new(),
            tile_days: Vec::new(),
            news: Vec::new(),
            robberies: 0,
            luck,
            day: 0,
            map,
            routes,
            beats,
            settlements,
            traders,
            gossip: vec![vec![base; towns]; towns],
            moves: Vec::new(),
            totals: Totals {
                made: zero.clone(),
                used: zero.clone(),
                eaten: zero.clone(),
                wanted_goods: zero.clone(),
                short_no_coin: zero.clone(),
                spent: [zero.clone(), zero.clone()],
                spent_services: [0.0; 2],
                short_no_stock: zero.clone(),
                spoiled: zero.clone(),
                shipped: zero.clone(),
                exported: zero.clone(),
                worked_up: zero.clone(),
                made_abroad: zero.clone(),
                imported: zero.clone(),
                ordered_abroad: zero.clone(),
                lost: zero.clone(),
                lordly: zero,
                minted: 0.0,
            },
            history: VecDeque::new(),
made_by: vec![0.0; config.recipes.len()],
                        snaps: VecDeque::new(),
            snap_days: snap::SNAP_DAYS,
            order: Vec::new(),
            log: None,
            rng,
            config,
        };
        let even = world.even_taste();
        for town in &mut world.settlements {
            town.taste = even.clone();
        }
        for (k, &tile) in sites[at_home..].iter().enumerate() {
            let town = world.abroad(k, tile);
            world.settlements.push(town);
        }
        world.hear_of_abroad();
        world.share_land();
        world.seat_lords();
        for s in 0..world.settlements.len() {
            world.staff(s);
        }
        // Towns begin equipped, and their markets expect the wear.
        if world.config.recipes.iter().any(|r| r.kit.is_some()) {
            world.equip();
            for s in 0..world.settlements.len() {
                world.retarget(s);
            }
        }
        world.open_stations();
        world
    }

    /// The town's coin as a price factor. It moves what people buy for
    /// themselves; a dealer's price for the rest is the same in rich and poor
    /// towns, or they would trade it back and forth.
    pub fn wealth(&self, s: usize, g: usize) -> f64 {
        if let Some(k) = self.settlements[s].outside {
            self.abroad_price(k, g) * self.money_level(s)
        } else if self.settlements[s].used[g] && !self.settlements[s].abroad_only.get(g).copied().unwrap_or(false) {
            let level = self.money_level(s);
            let town = &self.settlements[s];
            // A glut beyond what the town and its stores want is priced for
            // the ships, the more so the larger it is.
            let over = town.stock[g] - town.target[g] - town.held[g];
            if over > 0.0 && level > 1.0 && town.harbour && self.quay_prices() {
                level - (level - 1.0) * (over / (2.0 * town.target[g])).min(1.0)
            } else {
                level
            }
        } else {
            1.0
        }
    }

    /// How a town's stock of a good moves its price.
    pub fn scarcity(&self, s: usize, g: usize) -> f64 {
        self.scarcity_at(s, g, self.settlements[s].stock[g])
    }

    fn scarcity_at(&self, s: usize, g: usize, stock: f64) -> f64 {
        let town = &self.settlements[s];
        let mut stock = stock.max(1e-6);
        // What the warehouses have room to sit on changes hands at the usual
        // price, so a great load can be gathered or landed without moving it.
        if stock > town.target[g] {
            stock = (stock - town.held[g]).max(town.target[g]);
        }
        let ratio = town.target[g] / stock;
        let e = self.config.market.price_elasticity;
        // The usual sensitivities need no general power, which is slow in a
        // browser: three quarters is two square roots.
        let scarce = if e == 1.0 {
            ratio
        } else if e == 0.75 {
            (ratio * ratio.sqrt()).sqrt()
        } else {
            ratio.powf(e)
        }
        .clamp(self.config.market.scarcity_min, self.config.market.scarcity_max);
        // A market cannot use a mountain of anything.
        let room = (self.config.market.glut_full - stock / town.target[g]) / (self.config.market.glut_full - self.config.market.glut_from);
        let price = scarce * room.clamp(0.0, 1.0);
        let price = match (town.used[g], town.made_here[g]) {
            (true, _) => price,
            // A maker's market is never desperate for its own product.
            (false, true) => price.min(self.config.market.makers_price),
            (false, false) => 0.0,
        };
        price.max(self.config.market.worthless_price)
    }

    /// How much money a town holds compared with the start, as a price factor.
    pub fn money_level(&self, s: usize) -> f64 {
        let town = &self.settlements[s];
        // A market abroad goes by its coin against what it opened with, as a
        // town does: its prices rise as coin flows to it.
        if town.outside.is_some() {
            let share = town.market_cash / town.market_float.max(1e-9);
            return if town.market_float > 0.0 { share.clamp(self.config.market.coin_factor_min, self.config.market.coin_factor_max) } else { 1.0 };
        }
        let held = town.market_cash
            + town.household_cash
            + town.treasury
            + town.merchants.cash
            + self.quiet.as_ref().map_or_else(|| self.sites_cash(s), |q| q.sites_cash[s]);
        // Against what that many people held at the start.
        let people = f64::from(town.population.max(self.config.market.least_people_priced)) / f64::from(town.reference_people);
        (held / (town.opening_money * people)).clamp(self.config.market.coin_factor_min, self.config.market.coin_factor_max)
    }

    pub fn total_money(&self) -> f64 {
        let towns: f64 = self
            .settlements
            .iter()
            .map(|s| s.market_cash + s.household_cash + s.treasury + s.merchants.cash + s.sites.iter().map(|w| w.cash).sum::<f64>())
            .sum();
        towns
            + self.traders.iter().map(|t| t.cash).sum::<f64>()
            + self.treasury
            + self.lords.iter().map(|l| l.purse).sum::<f64>()
    }

    /// Units of a good in markets and packs.
    pub fn goods_in_world(&self, g: usize) -> f64 {
        let stored: f64 = self.settlements.iter().map(|s| s.stock[g] + s.merchants.stock.get(g).copied().unwrap_or(0.0)).sum();
        let carried: f64 = self
            .traders
            .iter()
            .flat_map(Trader::lots)
            .filter(|&(good, ..)| good == g)
            .map(|(_, amount, _)| amount)
            .sum();
        let ordered: f64 = self.shipments.iter().filter(|x| x.good == g).map(|x| x.amount).sum();
        let held: f64 = self
            .settlements
            .iter()
            .flat_map(|s| &s.sites)
            .map(|site| {
                let r = &self.config.recipes[site.recipe];
                let inputs: f64 = r.input_ids.iter().zip(&site.larder).filter(|x| x.0 .0 == g).map(|x| *x.1).sum();
                inputs + if r.output_id == g { site.unsold } else { 0.0 }
            })
            .sum();
        let kits: f64 = self
            .settlements
            .iter()
            .flat_map(|s| &s.sites)
            .filter(|site| self.config.recipes[site.recipe].kit.as_ref().is_some_and(|k| k.good_id == g))
            .map(|site| site.kit)
            .sum();
        stored + carried + held + kits + ordered
    }

    /// How much a price has moved from one day to the next, on average over
    /// the last `days`, as a share of the price.
    pub fn volatility(&self, s: usize, g: usize, days: usize) -> f64 {
        let from = self.history.len().saturating_sub(days + 1);
        let prices: Vec<f64> = self.history.iter().skip(from).filter_map(|d| d.price.get(s).map(|p| p[g])).collect();
        if prices.len() < 2 {
            return 0.0;
        }
        let moved: f64 = prices.windows(2).map(|p| (p[1] - p[0]).abs()).sum();
        moved / prices.iter().sum::<f64>().max(1e-9) * prices.len() as f64 / (prices.len() - 1) as f64
    }

    fn count_arrivals(&mut self) {
        let mut today = vec![[0.0; 2]; self.settlements.len()];
        for m in &self.moves {
            if let Move::Arrived { town, trader } = *m {
                let water = self.config.transports[self.traders[trader].mode].quay;
                today[town][usize::from(water)] += 1.0;
            }
        }
        for (town, today) in self.settlements.iter_mut().zip(today) {
            for (usual, today) in town.arrivals.iter_mut().zip(today) {
                *usual += (today - *usual) / 30.0;
            }
        }
    }

    fn sites_cash(&self, s: usize) -> f64 {
        self.settlements[s].sites.iter().map(|w| w.cash).sum()
    }

    fn quiet_figures(&self) -> Quiet {
        let towns = 0..self.settlements.len();
        Quiet {
            sites_cash: towns.clone().map(|s| self.sites_cash(s)).collect(),
            unguarded: towns.clone().map(|s| self.unguarded(s, |p| p.bandits)).collect(),
            patrols: towns.map(|s| self.patrols_of(s)).collect(),
        }
    }

    /// One day. The order says who comes first where there is not enough:
    ///
    /// 1. Misfortunes, roads, and what rots.
    /// 2. Markets abroad, goods that arrive, orders of food, and merchants, who so
    ///    have first pick of the shelves.
    /// 3. Each town in turn: work, then eating and buying, building and wages. Wages
    ///    take spare coin from the market before traders sell to it.
    /// 4. Traders, in a new order each day, with what is left.
    /// 5. Taxes, new coin, investment, new carriers and shops.
    /// 6. Births, deaths and moves; then the day is recorded.
    pub fn step(&mut self) {
        self.day += 1;
        self.moves.clear();
        self.misfortunes();
        self.weather_roads();
        self.spoil();
        self.spoil_stockrooms();
        for town in &mut self.settlements {
            town.stalls_used = 0;
            town.berths_used = 0;
            town.queued = 0;
        }
        // Those still working a load keep their places.
        for t in &self.traders {
            if let (Place::At(s), true) = (t.place, t.handling > 0.0) {
                let town = &mut self.settlements[s];
                if self.config.transports[t.mode].quay {
                    town.berths_used += 1;
                } else {
                    town.stalls_used += 1;
                }
            }
        }
        self.trade_abroad();
        if self.config.market.outside_news_daily {
            self.hear_of_abroad();
        }
        self.land_cargoes();
        self.provision();
        self.merchants();
        for s in 0..self.settlements.len() {
            if self.settlements[s].outside.is_some() {
                continue;
            }
            // Nobody works or eats where nobody lives.
            self.settle(s);
            if self.settlements[s].population > 0 {
                self.work(s);
                self.consume(s);
                self.build(s);
            }
            self.pay_wages(s);
            self.reckon(s);
        }
        // Shuffle so that no trader always gets the first pick of a market.
        let mut order = std::mem::take(&mut self.order);
        order.clear();
        order.extend(0..self.traders.len());
        for i in (1..order.len()).rev() {
            order.swap(i, self.rng.below(i + 1));
        }
        self.quiet = Some(self.quiet_figures());
        for &i in &order {
            self.act(i);
        }
        self.quiet = None;
        self.order = order;
        self.average_offtake();
        self.count_arrivals();
        for s in 0..self.settlements.len() {
            self.note_loads(s);
        }
        self.rule();
        self.mint();
        self.invest();
        self.fleet();
        self.close_shops();
        self.open_shops();
        self.live();
        for s in 0..self.settlements.len() {
            self.settle(s);
        }
        self.record();
        if self.day.is_multiple_of(self.snap_days) {
            self.keep_snap();
        }
        if let Some(mut log) = self.log.take() {
            log.sample(self);
            self.log = Some(log);
        }
    }

    /// Traffic fades a little each day. Now and then, tracks and roads are
    /// made or lost to match it, and land routes are worked out again.
    fn weather_roads(&mut self) {
        let roads = &self.config.roads;
        for heat in &mut self.map.traffic {
            *heat *= 1.0 - roads.fade_per_day;
        }
        if !self.day.is_multiple_of(roads.review_days) || !self.map.rebuild_roads(roads) {
            return;
        }
        self.reroute();
        self.open_stations();
    }

    /// Finds the ways overland again, as the roads now lie.
    fn reroute(&mut self) {
        let roads = &self.config.roads;
        let sites: Vec<usize> = self.settlements.iter().map(|s| s.tile).collect();
        for (table, transport) in self.routes.iter_mut().zip(&self.config.transports) {
            if transport.needs.is_some() {
                // Roads do not move a railway, only how much of it they follow.
                table.recount_worn(&self.map);
            } else if !transport.quay {
                // No road leads abroad, so there is no time out to sea to add.
                *table = Routes::new(&self.map, &sites, transport, roads, self.config.map.km_per_tile);
            }
        }
    }

    /// Takes over the worn ways and the market news of a rehearsal, so that an
    /// old land does not open trackless and deaf. Coin, goods and people are
    /// left as they were laid out.
    fn inherit(&mut self, trial: World) {
        self.map = trial.map;
        self.reroute();
        self.open_stations();
        let towns = self.settlements.len();
        let dated = |mut r: Report| {
            r.day = 0;
            r
        };
        for (here, news) in self.gossip.iter_mut().enumerate() {
            *news = trial.gossip[here][..towns].iter().cloned().map(dated).collect();
        }
        for t in &mut self.traders {
            for (town, report) in &mut t.known {
                *report = self.gossip[t.home][*town].clone();
            }
        }
        self.share_land();
    }

    fn spoil_stockrooms(&mut self) {
        for s in 0..self.settlements.len() {
            for w in 0..self.settlements[s].sites.len() {
                let kind = self.settlements[s].sites[w].recipe;
                let output = self.config.recipes[kind].output_id;
                if self.config.goods[output].spoil > 0.0 {
                    let lost = self.settlements[s].sites[w].unsold * (self.config.goods[output].spoil * self.keeping(output)).min(1.0);
                    self.settlements[s].sites[w].unsold -= lost;
                    self.totals.spoiled[output] += lost;
                }
                for k in 0..self.settlements[s].sites[w].larder.len() {
                    let g = self.config.recipes[kind].input_ids[k].0;
                    if self.config.goods[g].spoil == 0.0 {
                        continue;
                    }
                    let lost = self.settlements[s].sites[w].larder[k] * (self.config.goods[g].spoil * self.keeping(g)).min(1.0);
                    self.settlements[s].sites[w].larder[k] -= lost;
                    self.totals.spoiled[g] += lost;
                }
            }
        }
    }

    fn spoil(&mut self) {
        let keeping: Vec<f64> = (0..self.config.goods.len()).map(|g| self.keeping(g)).collect();
        // What a market owes for consigned goods shrinks as its stock spoils,
        // or claims on goods long gone would pile up for good.
        if self.config.market.unpaid == Unpaid::Consign && self.config.market.consign_spoils_own {
            for town in self.settlements.iter_mut().filter(|t| t.outside.is_none()) {
                for site in &mut town.sites {
                    let g = self.config.recipes[site.recipe].output_id;
                    site.owed *= 1.0 - (self.config.goods[g].spoil * keeping[g]).min(1.0);
                }
            }
        } else if self.config.market.unpaid == Unpaid::Consign {
            for town in self.settlements.iter_mut().filter(|t| t.outside.is_none()) {
                let (mut held, mut lost) = (0.0, 0.0);
                for (g, good) in self.config.goods.iter().enumerate() {
                    let value = town.stock[g] * good.base_price;
                    held += value;
                    lost += value * (good.spoil * keeping[g]).min(1.0);
                }
                if held > 0.0 {
                    for site in &mut town.sites {
                        site.owed *= 1.0 - lost / held;
                    }
                }
            }
        }
        for (g, good) in self.config.goods.iter().enumerate().filter(|(_, good)| good.spoil > 0.0) {
            // What lies abroad is kept up by the wide world, not by us.
            for town in self.settlements.iter_mut().filter(|t| t.outside.is_none()) {
                let lost = town.stock[g] * (good.spoil * keeping[g]).min(1.0);
                town.stock[g] -= lost;
                self.totals.spoiled[g] += lost;
            }
            for t in &mut self.traders {
                let main = t.cargo.iter_mut().map(|(c, n)| (*c, n));
                for (carried, amount) in main.chain(t.extra.iter_mut().map(|(c, n, _)| (*c, n))) {
                    if carried == g {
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
    /// Workshops adjust to profit, buy inputs, and sell their output.
    /// What has been cut or dug grows back, where it can.
    fn regrow(&mut self, s: usize) {
        for (r, recipe) in self.config.recipes.iter().enumerate() {
            if recipe.deposit > 0.0 && recipe.regrow > 0.0 && self.settlements[s].dug[r] > 0.0 {
                let ground = self.ground(s, recipe);
                self.settlements[s].dug[r] = (self.settlements[s].dug[r] - ground * recipe.regrow).max(0.0);
            }
        }
    }

    fn work(&mut self, s: usize) {
        self.regrow(s);
        for w in 0..self.settlements[s].sites.len() {
            let kind = self.settlements[s].sites[w].recipe;
            let output = self.config.recipes[kind].output_id;
            let inputs = self.config.recipes[kind].input_ids.len();
            let capacity = self.settlements[s].sites[w].capacity;

            let cost = self.input_cost(s, kind);
            let price = self.price(s, output);
            let worth_it = self.worth_making(s, output, price + self.byproduct_worth(s, kind), cost);
            // A craft the guild forbids here stands shut.
            let goal = match () {
                _ if self.settlements[s].population < self.config.policies.bannmeile_people && self.least_for(kind) > self.config.recipes[kind].min_people => 0.0,
                _ if worth_it => 1.0,
                _ => 0.05,
            };
            let level = self.settlements[s].sites[w].level;
            let level = level + (goal - level).clamp(-0.05, 0.05);
            let in_season = self.yield_factor(s, self.settlements[s].sites[w].recipe);

            // Limited by the inputs on the shelf and the cash to buy them.
            let hands = self.per_worker(s, kind) * self.workers(s, w);
            let mut units = (capacity * level).min(hands) * in_season * self.kit_factor(s, w) * self.tech_factor(s, w);
            // Work that pays finds backers, or a workshop once out of coin
            // could never start again.
            if worth_it && cost > 0.0 {
                let short = cost * units * 1.1 - self.settlements[s].sites[w].cash;
                let town = &mut self.settlements[s];
                let stake = short.min(town.household_cash * INVESTMENT).max(0.0);
                town.household_cash -= stake;
                town.sites[w].cash += stake;
            }
            self.settlements[s].sites[w].larder.resize(inputs, 0.0);
            let larder = self.settlements[s].sites[w].larder.clone();
            for (k, (&(g, n), laid)) in self.config.recipes[kind].input_ids.iter().zip(&larder).enumerate() {
                let stand_in = self.config.recipes[kind].substitute_ids[k].map_or(0.0, |(other, rate)| self.settlements[s].stock[other] / rate);
                units = units.min((self.settlements[s].stock[g] + laid + stand_in) / n);
            }
            // No use making what there is nowhere to put.
            let days = self.config.labour.stockroom_days;
            let unsold = self.settlements[s].sites[w].unsold;
            units = units.min(self.room_for(s, output) + (days * capacity - unsold).max(0.0));
            if cost > 0.0 {
                let cash = self.settlements[s].sites[w].cash.max(0.0);
                units = self.affordable(s, kind, units.min(cash / (cost * 1.1)), &larder, cash);
            }
            for k in 0..inputs {
                let (g, n) = self.config.recipes[kind].input_ids[k];
                // The stockroom first, then the market.
                let used = (units * n).min(larder[k]);
                let mut short = units * n - used;
                // Whatever stands in for it, while that is the cheaper.
                if let Some((other, rate)) = self.config.recipes[kind].substitute_ids[k] {
                    if self.price(s, other) * rate < self.price(s, g) || self.settlements[s].stock[g] < short {
                        let (got, spent) = self.take(s, other, short * rate, f64::MAX);
                        self.settlements[s].sites[w].cash -= spent;
                        self.totals.used[other] += got;
                        self.totals.worked_up[other] += got;
                        short -= got / rate;
                    }
                }
                let (got, spent) = self.take(s, g, short.max(0.0), f64::MAX);
                self.settlements[s].sites[w].cash -= spent;
                self.totals.used[g] += used + got;
                self.totals.worked_up[g] += used + got;
                self.settlements[s].sites[w].larder[k] -= used;
                // Lay a little more by each day, from coin to spare.
                let short = units * n * days - self.settlements[s].sites[w].larder[k];
                if short > 0.0 {
                    let cash = self.settlements[s].sites[w].cash.max(0.0) * 0.5;
                    let (got, spent) = self.take(s, g, short.min(units * n * 0.25), cash);
                    self.settlements[s].sites[w].cash -= spent;
                    self.settlements[s].sites[w].larder[k] += got;
                }
            }
            // A poor price is waited out, while there is room to hold the goods.
            let poor = days > 0.0 && self.price(s, output) < self.config.goods[output].base_price * self.config.market.work_floor * 2.0;
            // The makers of food set by their own meals first.
            let food = self.config.goods[output].food;
            let kept = if food > 0.0 { (units * self.config.market.own_food).min(self.settlements[s].groups[w].people / food) } else { 0.0 };
            self.settlements[s].groups[w].kept = (output, kept);
            // Counted as earned, or growing your own would look like poor work.
            self.settlements[s].groups[w].takings += kept * price;
            let to_sell = units - kept;
            let offered = if poor {
                (to_sell + unsold - days * capacity).max(0.0)
            } else {
                to_sell + unsold.min(to_sell.max(capacity * 0.25))
            };
            let offered = offered.min(self.room_for(s, output));
            let offered = if self.config.market.unpaid == Unpaid::Wait { offered.min(self.can_pay_for(s, output)) } else { offered };
            let earned = self.sell_for(s, w, output, offered);
            self.settlements[s].sites[w].unsold += to_sell - offered;
            let mut earned = earned;
            for k in 0..self.config.recipes[kind].byproduct_ids.len() {
                let (g, n) = self.config.recipes[kind].byproduct_ids[k];
                let extra = (units * n).min(self.room_for(s, g));
                let extra = if self.config.market.unpaid == Unpaid::Wait { extra.min(self.can_pay_for(s, g)) } else { extra };
                earned += self.sell_for(s, w, g, extra);
                self.totals.made[g] += extra;
            }
            self.totals.made[output] += units;
            self.made_by[kind] += units;
            let carried = (earned > 0.0).then(|| self.carry_to_market(s, offered * self.config.goods[output].bulk, earned)).unwrap_or(0.0);
            let site = &mut self.settlements[s].sites[w];
            site.cash += earned - carried;
            site.level = level;
            site.made = units;
            self.settlements[s].dug[kind] += units;
            self.wear_and_replace(s, w, level);
        }
    }

    /// No preference among foods, as a town starts.
    fn even_taste(&self) -> Vec<f64> {
        let foods = self.config.goods.iter().filter(|g| g.food > 0.0).count().max(1) as f64;
        self.config.goods.iter().map(|g| if g.food > 0.0 { 1.0 / foods } else { 0.0 }).collect()
    }

    fn acquire_taste(&mut self, s: usize, meals: &[f64]) {
        let total: f64 = meals.iter().sum();
        if total <= 0.0 {
            return;
        }
        let days = self.config.market.demand_days;
        for (taste, &eaten) in self.settlements[s].taste.iter_mut().zip(meals) {
            *taste += (eaten / total - *taste) / days;
        }
    }

    /// How many times the usual goods a budget buys.
    fn comfort_for(&self, budget: f64, usual: f64) -> f64 {
        let p = &self.config.people;
        if usual <= 0.0 {
            return 1.0;
        }
        let spare = (budget / usual - p.comfort_plenty).max(0.0);
        1.0 + (p.comfort_most - 1.0) * spare / (spare + p.comfort_plenty)
    }

    /// Work needs a margin, and stops when the market is overstocked.
    /// What a unit's inputs cost, taking whatever stands in where cheaper.
    pub(crate) fn input_cost(&self, s: usize, recipe: usize) -> f64 {
        let r = &self.config.recipes[recipe];
        r.input_ids
            .iter()
            .enumerate()
            .map(|(k, &(g, n))| {
                let own = self.price(s, g);
                n * r.substitute_ids.get(k).copied().flatten().map_or(own, |(other, rate)| own.min(self.price(s, other) * rate))
            })
            .sum()
    }

    /// Whether the market and what stands in hold the inputs of `units`.
    pub(crate) fn can_supply(&self, s: usize, recipe: usize, units: f64) -> bool {
        let r = &self.config.recipes[recipe];
        let stock = &self.settlements[s].stock;
        r.input_ids.iter().enumerate().all(|(k, &(g, n))| {
            stock[g] + r.substitute_ids.get(k).copied().flatten().map_or(0.0, |(other, rate)| stock[other] / rate) >= n * units
        })
    }

    /// What the by-products of a unit fetch.
    pub(crate) fn byproduct_worth(&self, s: usize, recipe: usize) -> f64 {
        self.config.recipes[recipe].byproduct_ids.iter().map(|&(g, n)| self.price(s, g) * n).sum()
    }

    /// What a maker is really paid at a price and really pays for inputs.
    pub(crate) fn at_the_stall(&self, s: usize, price: f64, cost: f64) -> (f64, f64) {
        if self.config.market.true_craft_margin { (price * self.bid() * self.solvency(s), cost * self.ask()) } else { (price, cost) }
    }

    fn worth_making(&self, s: usize, output: usize, price: f64, cost: f64) -> bool {
        let floor = self.config.goods[output].base_price * self.config.market.work_floor * self.wealth(s, output);
        // Work with nothing to pay for keeps the floor, or it would go on until
        // the store was full.
        let on_cost = self.config.market.crafts_stop_on_cost && cost > 0.0;
        let (paid, spent) = self.at_the_stall(s, price, cost);
        paid * self.config.market.work_margin > spent && (on_cost || price > floor || self.laying_by(s, output))
    }

    fn consume(&mut self, s: usize) {
        let (mut meals_wanted, mut meals_eaten) = (0.0, 0.0);
        let (mut no_food, mut no_money) = (0.0, 0.0);
        let (mut goods_wanted, mut goods_got) = (0.0, 0.0);
        let lent = self.is_lent();
        let mut meals_of = vec![0.0; self.config.goods.len()];
        // Each trade buys for itself. Who gets to the stalls first changes
        // daily, so that none is always last.
        let trades = self.settlements[s].groups.len();
        let mut service = self.service_day(s);
        let mut short = vec![0.0; self.config.goods.len()];
        for turn in 0..trades {
        let w = (turn + self.day as usize) % trades;
        let (population, cash) = (self.settlements[s].groups[w].people, self.settlements[s].groups[w].purse);
        let (mut own_wanted, mut own_eaten) = (0.0, 0.0);
        // Owners live as their own tier; the trades' households as the others.
        let owner_tier = self.config.ownership.as_ref().map(|o| o.tier);
        let owning = self.owners(s) == Some(w);
        let mine = |t: usize| owner_tier.is_none_or(|o| (t == o) == owning);
        let shares: f64 = (0..self.config.tiers.len()).filter(|&t| mine(t)).map(|t| self.config.tiers[t].share).sum();
        let means_in_all: f64 = (0..self.config.tiers.len()).filter(|&t| mine(t)).map(|t| self.config.tiers[t].share * self.config.tiers[t].means).sum();
        // What the trade set by of its own making is eaten before any is bought.
        let (grown, amount) = std::mem::take(&mut self.settlements[s].groups[w].kept);
        let mut own_store = amount * self.config.goods[grown].food;
        for t in (0..self.config.tiers.len()).filter(|&t| mine(t)) {
            let tier = &self.config.tiers[t];
            let (share, means, meals) = (tier.share, tier.means, tier.meals);
            let count = population * share / shares;
            // Each tier can spend its share of the group's coin.
            let mut budget =
                (cash * share * means / means_in_all).min(self.settlements[s].groups[w].purse).min(self.settlements[s].household_cash);
            let start = budget;

            // Meals first, always from whichever food is cheapest right now.
            let wanted = count * meals;
            let mut eaten = own_store.min(wanted);
            if eaten > 0.0 {
                own_store -= eaten;
                meals_of[grown] += eaten;
                self.totals.eaten[grown] += eaten / self.config.goods[grown].food;
                self.totals.spent[usize::from(owning)][grown] += eaten / self.config.goods[grown].food * self.price(s, grown);
            }
            for k in 0..self.config.tiers[t].diet_ids.len() {
                let (g, part) = self.config.tiers[t].diet_ids[k];
                let (got, spent) = self.buy_liked_food(s, g, wanted * part, wanted - eaten, budget, lent);
                budget -= spent;
                eaten += got * self.config.goods[g].food;
                meals_of[g] += got * self.config.goods[g].food;
                self.totals.eaten[g] += got;
                self.totals.spent[usize::from(owning)][g] += spent;
            }
            while wanted - eaten > 1e-6 {
                let cheapest = (0..self.config.goods.len())
                    .filter(|&g| self.config.goods[g].food > 0.0 && self.settlements[s].stock[g] > 1e-6 && !(lent && self.config.goods[g].meat))
                    .min_by(|&a, &b| {
                        let per_meal = |g: usize| self.price(s, g) / self.config.goods[g].food;
                        per_meal(a).total_cmp(&per_meal(b))
                    });
                let Some(g) = cheapest else {
                    no_food += wanted - eaten;
                    break;
                };
                let food = self.config.goods[g].food;
                // Bigger bites of a bigger need, so a city takes no longer than
                // a village.
                let lot = (wanted / food * 0.01).max(2.0);
                let (got, spent) = self.take(s, g, ((wanted - eaten) / food).min(lot), budget);
                if got <= 1e-9 {
                    no_money += wanted - eaten;
                    break;
                }
                budget -= spent;
                eaten += got * food;
                self.totals.spent[usize::from(owning)][g] += spent;
                    meals_of[g] += got * food;
                self.totals.eaten[g] += got;
            }
            meals_wanted += wanted;
            own_wanted += wanted;
            own_eaten += eaten;
            meals_eaten += eaten;

            // With coin to spare, a household buys more than the usual.
            let usual: f64 = self.config.tiers[t].good_ids.iter().map(|&(g, n)| count * n * self.asking(s, g)).sum();
            let more = self.comfort_for(budget, usual);
            // Coin that is for services, where the pack shares it out.
            let set_by = self.config.tiers[t].spend_services.map(|x| x * budget);
            if set_by.is_some() || self.config.market.share_goods_budget {
                budget -= set_by.unwrap_or(0.0);
                let (wanted, got) = self.buy_shared(s, t, count, more, lent, owning, &mut budget, &mut short);
                budget += set_by.unwrap_or(0.0);
                goods_wanted += wanted;
                goods_got += got;
            } else {
                for k in 0..self.config.tiers[t].good_ids.len() {
                    let Some((g, wanted)) = self.wanted_good(s, t, k, count, lent) else { continue };
                    let (got, spent) = self.take(s, g, wanted * more, budget);
                    budget -= spent;
                    self.totals.eaten[g] += got;
                    self.totals.spent[usize::from(owning)][g] += spent;
                    // Needs are met by the usual amount; the rest is extra.
                    goods_wanted += wanted;
                    goods_got += got.min(wanted);
                    self.note_shortage(g, wanted, got, &mut short);
                }
            }
            self.settlements[s].household_cash -= start - budget;
            self.settlements[s].groups[w].purse -= start - budget;
            let for_services = set_by.unwrap_or(budget.max(0.0) * self.config.labour.service_budget);
            let paid = self.buy_services(s, w, t, count, more, for_services, &mut service);
            self.totals.spent_services[usize::from(owning)] += paid;
        }
        self.settlements[s].groups[w].fed = if own_wanted > 0.0 { own_eaten / own_wanted } else { 1.0 };
        }
        self.tally_shortages(s, &short);
        self.acquire_taste(s, &meals_of);
        self.note_services(s, service);
        let town = &mut self.settlements[s];
        town.missed_no_food = no_food;
        town.missed_no_money = no_money;
        town.fed = if meals_wanted > 0.0 { meals_eaten / meals_wanted } else { 1.0 };
        town.supplied = if goods_wanted > 0.0 { goods_got / goods_wanted } else { 1.0 };
    }

    /// Buys up to `meals` of a food these households like, of the `needed` they
    /// still want, without spending what the rest of the day's meals will cost.
    /// Returns the units and the coin.
    fn buy_liked_food(&mut self, s: usize, g: usize, meals: f64, needed: f64, budget: f64, lent: bool) -> (f64, f64) {
        let good = &self.config.goods[g];
        let cheapest = self.cheapest_meal(s);
        let each = self.price(s, g) / good.food;
        if (lent && good.meat) || self.settlements[s].stock[g] <= 1e-6 || each <= 0.0 {
            return (0.0, 0.0);
        }
        let meals = (meals * (self.config.people.diet_dearer * cheapest / each).min(1.0)).min(needed);
        let spare = budget - (needed - meals) * cheapest;
        if meals <= 0.0 || spare <= 0.0 {
            return (0.0, 0.0);
        }
        self.take(s, g, meals / self.config.goods[g].food, spare)
    }

    /// The `k`th everyday good of a tier as these households would buy it now,
    /// and the usual amount of it. Nothing where they go without it in Lent.
    fn wanted_good(&self, s: usize, t: usize, k: usize, count: f64, lent: bool) -> Option<(usize, f64)> {
        let tier = &self.config.tiers[t];
        let (mut g, per_head) = tier.good_ids[k];
        // Buy what meets the same want for less, if it is to be had.
        if let Some(other) = tier.swap_ids[k] {
            let stock = &self.settlements[s].stock;
            if (lent && self.config.goods[g].meat) || (stock[other] > 1e-6 && (stock[g] <= 1e-6 || self.asking(s, other) < self.asking(s, g))) {
                g = other;
            }
        }
        // With nothing to take its place, a household goes without.
        (!(lent && self.config.goods[g].meat)).then_some((g, count * per_head))
    }

    /// Counts what of the usual amount was not had, and why.
    fn note_shortage(&mut self, g: usize, wanted: f64, got: f64, short: &mut [f64]) {
        self.totals.wanted_goods[g] += wanted;
        short[g] += (wanted - got).max(0.0);
    }

    /// Why a town's households went short, once they have all shopped. What is
    /// still on the stall was not to be had for their coin; the rest was not
    /// there. Counted once for the town, so that one heap of goods is not set
    /// against every trade's shortage in turn.
    fn tally_shortages(&mut self, s: usize, short: &[f64]) {
        for (g, &unmet) in short.iter().enumerate() {
            let on_stall = self.settlements[s].stock[g].max(0.0).min(unmet);
            self.totals.short_no_coin[g] += on_stall;
            self.totals.short_no_stock[g] += unmet - on_stall;
        }
    }

    /// Buys a tier's everyday goods, each with its share of the coin where
    /// there is not enough for all, by the tier's weights or by cost, then spends what is left over on those
    /// still short. Returns the usual amount wanted and how much of it was had.
    fn buy_shared(&mut self, s: usize, t: usize, count: f64, more: f64, lent: bool, owning: bool, budget: &mut f64, short: &mut [f64]) -> (f64, f64) {
        let (mut basket, mut weights) = (Vec::new(), Vec::new());
        for k in 0..self.config.tiers[t].good_ids.len() {
            if let Some(want) = self.wanted_good(s, t, k, count, lent) {
                basket.push(want);
                weights.push(self.config.tiers[t].spend_goods[k]);
            }
        }
        let weighed: f64 = weights.iter().sum();
        let cost: Vec<f64> = basket.iter().map(|&(g, wanted)| wanted * more * self.asking(s, g)).collect();
        let (all, start): (f64, f64) = (cost.iter().sum(), *budget);
        let mut got = vec![0.0; basket.len()];
        for (k, &(g, wanted)) in basket.iter().enumerate() {
            let most = if start >= all || all <= 1e-9 { *budget } else { (start * if weighed > 0.0 { weights[k] / weighed } else { cost[k] / all }).min(*budget) };
            let (amount, spent) = self.take(s, g, wanted * more, most);
            *budget -= spent;
            self.totals.spent[usize::from(owning)][g] += spent;
            got[k] += amount;
        }
        for (k, &(g, wanted)) in basket.iter().enumerate() {
            if *budget > 1e-6 && got[k] < wanted {
                let (amount, spent) = self.take(s, g, wanted - got[k], *budget);
                *budget -= spent;
                self.totals.spent[usize::from(owning)][g] += spent;
                got[k] += amount;
            }
        }
        let (mut wanted_all, mut had) = (0.0, 0.0);
        for (&(g, wanted), &amount) in basket.iter().zip(&got) {
            self.totals.eaten[g] += amount;
            wanted_all += wanted;
            had += amount.min(wanted);
            self.note_shortage(g, wanted, amount, short);
        }
        (wanted_all, had)
    }

    /// Workshops and the market pass spare cash back to households.
    fn pay_wages(&mut self, s: usize) {
        for w in 0..self.settlements[s].sites.len() {
            let site = &self.settlements[s].sites[w];
            let keep = self.kept_back(site);
            let spare = (site.cash - keep).max(0.0) * self.config.market.wage_sweep;
            self.settlements[s].sites[w].cash -= spare;
            self.earn(s, w, spare);
        }
        self.settle_consignments(s);
        let town = &mut self.settlements[s];
        // The market belongs to the town: households share its gains, and help
        // to clear its debts.
        let kept = town.market_float * self.config.market.keep_floats;
        let moved = if town.market_cash > kept {
            (town.market_cash - kept) * self.config.market.sweep
        } else {
            // Short of its float, households help it out.
            ((town.market_cash - town.market_float).min(0.0) * 0.2).max(-town.household_cash * 0.05)
        };
        let moved = match self.owners(s) {
            Some(k) if moved < 0.0 && self.config.ownership.as_ref().is_some_and(|o| o.losses_from_owners_only) => {
                moved.max(-self.settlements[s].groups[k].purse.max(0.0))
            }
            _ => moved,
        };
        let town = &mut self.settlements[s];
        town.market_cash -= moved;
        town.household_cash += moved;
        if moved > 0.0 {
            self.to_owners(s, moved);
        } else if let Some(k) = self.owners(s) {
            let days = self.config.ownership.as_ref().map_or(0.0, |o| o.losses_spare_days);
            let kept = if days > 0.0 { days * self.cheapest_meal(s) * self.settlements[s].groups[k].people } else { 0.0 };
            // What they do not pay comes out of what goes round the town.
            let group = &mut self.settlements[s].groups[k];
            group.purse -= (-moved).min((group.purse - kept).max(0.0));
        }
    }

    fn act(&mut self, i: usize) {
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
                let treat = (self.traders[i].cash - comfortable).max(0.0) * 0.25;
                // Abroad there is nobody to treat, to stake a newcomer, or to
                // change vehicles with.
                let abroad = self.settlements[here].outside.is_some();
                if !abroad {
                    let spent = self.pay(i, here, treat);
                    self.traders[i].spent += spent;
                    self.to_owners(here, spent);
                    self.restake(i, here);
                }
                if self.traders[i].cargo.is_some() {
                    // Still waiting to unload.
                    self.pay(i, here, self.resting(self.traders[i].mode));
                    if !self.sell(i, here) {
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
    fn pay(&mut self, i: usize, town: usize, amount: f64) -> f64 {
        let paid = amount.min(self.traders[i].cash).max(0.0);
        self.traders[i].cash -= paid;
        // What a voyage costs abroad is spent by the crew's own households, so
        // that only trade in goods moves a market's coin.
        let home = self.traders[i].home;
        let town = if self.settlements[town].outside.is_some() { home } else { town };
        self.settlements[town].household_cash += paid;
        paid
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
            (t.mark, t.marked, t.spent) = (start + self.config.transports[0].price, self.day, 0.0);
            self.traders[i].known = self.beats[0][here]
                .iter()
                .map(|&t| (t, self.gossip[here][t].clone()))
                .collect();
        }
    }

    /// Meals a town's own land and waters can give in a day, over those it
    /// wants.
    pub(crate) fn own_food_share(&self, s: usize) -> f64 {
        let town = &self.settlements[s];
        let grown: f64 = town
            .sites
            .iter()
            .filter(|x| !self.config.recipes[x.recipe].land.is_empty())
            .map(|x| x.capacity * self.config.goods[self.config.recipes[x.recipe].output_id].food)
            .sum();
        let wanted: f64 = self.config.tiers.iter().map(|t| t.share * t.meals).sum::<f64>() * f64::from(town.population);
        grown / wanted.max(1e-9)
    }

    /// Whether no meat is eaten today.
    pub fn is_lent(&self) -> bool {
        self.day.checked_rem(self.config.seasons.year_days).is_some_and(|day| day < self.config.policies.lent_days)
    }

    /// The fewest people a town needs for a trade, guild rules included.
    pub(crate) fn least_for(&self, r: usize) -> u32 {
        let recipe = &self.config.recipes[r];
        if recipe.land.is_empty() && self.config.goods[recipe.output_id].food == 0.0 {
            recipe.min_people.max(self.config.policies.bannmeile_people)
        } else {
            recipe.min_people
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
    fn worth(&self, i: usize) -> f64 {
        let t = &self.traders[i];
        t.cash + t.lots().map(|(_, amount, paid)| amount * paid).sum::<f64>() + self.config.transports[t.mode].price
    }

    /// Coin a day that keeps a carrier at home here.
    fn living(&self, s: usize, meals: f64) -> f64 {
        let food = (0..self.config.goods.len())
            .filter(|&g| self.config.goods[g].food > 0.0)
            .map(|g| self.price(s, g) / self.config.goods[g].food)
            .fold(f64::INFINITY, f64::min);
        if food.is_finite() { food * meals } else { 0.0 }
    }

    /// Carriers that have not made a living give up, and owners set up new ones
    /// where those there are have been doing well.
    fn fleet(&mut self) {
        let Some(grow) = self.config.traders.grow.clone() else { return };
        if self.day % grow.review_days.max(1) != 0 {
            return;
        }
        let towns = self.settlements.len();
        // Those of each town, and what they have lately made a day.
        let mut based = vec![(0usize, 0.0, 0.0); towns];
        for (i, t) in self.traders.iter().enumerate().filter(|t| !t.1.retired) {
            based[t.home].0 += 1;
            let days = self.day.saturating_sub(t.marked);
            if days >= grow.judged_days / 2 {
                based[t.home].1 += (self.worth(i) - t.mark + t.spent) / days as f64;
                based[t.home].2 += 1.0;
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
            let poor = made < living[t.home] && t.cargo.is_none() && t.handling <= 0.0;
            if poor && self.settlements[here].outside.is_none() {
                based[t.home].0 -= 1;
                self.retire(i, here);
            } else {
                let worth = self.worth(i);
                let t = &mut self.traders[i];
                (t.mark, t.marked, t.spent) = (worth, self.day, 0.0);
            }
        }
        for s in 0..towns {
            let town = &self.settlements[s];
            if town.outside.is_some() || town.population == 0 {
                continue;
            }
            let Some(k) = self.owners(s) else { continue };
            let (count, made, judged) = based[s];
            // What those of the town have made a day, over what keeps them.
            // A town with none has nothing to judge by but the news, and tries
            // one.
            let spare = if count == 0 { f64::INFINITY } else if judged > 0.0 { made / judged - living[s] } else { 0.0 };
            if spare <= 0.0 {
                continue;
            }
            // The vehicle that would repay soonest what it and its load cost.
            let mut best: Option<(f64, usize)> = None;
            for mode in 0..self.config.transports.len() {
                let own = &self.config.transports[mode];
                if own.from_year > self.year() || self.beats[mode][s].is_empty() {
                    continue;
                }
                let cost = own.price + self.stake_of(mode);
                let news = self.beats[mode][s].iter().map(|&t| (t, &self.gossip[s][t]));
                let day = self.options(s, mode, self.stake_of(mode), news).iter().map(|o| o.0).fold(0.0, f64::max);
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
    fn set_up(&mut self, s: usize, mode: usize, cash: f64) {
        let known = self.beats[mode][s].iter().map(|&t| (t, self.gossip[s][t].clone())).collect();
        let new = Trader { home: s, mode, place: Place::At(s), cash, cargo: None, paid: 0.0, extra: Vec::new(), handling: 0.0, bound: None, busy: self.day, known, retired: false, mark: cash + self.config.transports[mode].price, marked: self.day, spent: 0.0 };
        match self.traders.iter().position(|t| t.retired) {
            Some(i) => self.traders[i] = new,
            None => self.traders.push(new),
        }
    }

    /// Gives up the trade, taking the coin home to where they stand.
    fn retire(&mut self, i: usize, here: usize) {
        let t = &mut self.traders[i];
        t.retired = true;
        let coin = std::mem::take(&mut t.cash);
        self.settlements[here].household_cash += coin;
        self.to_owners(here, coin);
    }

    /// Opens with the carriers the rehearsal ended with: as many of each kind
    /// in each town, staked from its own coin.
    fn take_fleet(&mut self, trial: &World) {
        if self.config.traders.grow.is_none() {
            return;
        }
        for i in 0..self.traders.len() {
            let home = self.traders[i].home;
            self.retire(i, home);
        }
        let towns = self.settlements.len();
        for t in trial.traders.iter().filter(|t| !t.retired && t.home < towns) {
            let town = &mut self.settlements[t.home];
            let stake = self.config.traders.starting_cash.max(self.config.transports[t.mode].capacity * self.config.traders.capital_per_load).min(town.household_cash);
            town.household_cash -= stake;
            self.set_up(t.home, t.mode, stake);
        }
    }

    fn upkeep(&self, i: usize) -> f64 {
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
        self.learn(i, here);
        let current = self.traders[i].mode;
        let resale = (self.config.transports[current].price * RESALE)
            .min(self.settlements[here].household_cash);
        let cash = self.traders[i].cash + resale;
        let top = |o: Vec<(f64, usize, usize, f64)>| o.iter().map(|o| o.0).fold(0.0, f64::max);
        let known = self.traders[i].known.iter().map(|k| (k.0, &k.1));
        let now = top(self.options(here, current, self.traders[i].cash, known));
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
            let other = top(self.options(here, mode, cash - price, news));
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
            self.to_owners(here, price - resale);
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
        if self.traders[i].cargo.is_some() {
            self.sell(i, here);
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
        if !self.config.market.count_laytime {
            return 0.0;
        }
        let days = |s: usize| {
            let day = self.handled_in_a_day(mode, s);
            if day > 0.0 { (bulk / day).ceil() } else { 0.0 }
        };
        // It leaves on the day the last is in.
        (days(from) - 1.0).max(0.0) + days(to)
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
    pub(crate) fn set_out(&mut self, i: usize, from: usize, to: usize) {
        self.depart(i, from, to);
        if matches!(self.traders[i].place, Place::Road { .. }) {
            self.moves.push(Move::Departed { town: from, trader: i });
        }
    }

    /// Unloads and sells, if there is room. Returns false if the trader must
    /// wait.
    fn sell(&mut self, i: usize, here: usize) -> bool {
        let mut claimed = false;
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
        self.settlements[here].household_cash -= duty;
        self.settlements[here].treasury += duty;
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

    /// A workshop's sale to its market. Returns the coin paid now.
    fn sell_for(&mut self, s: usize, w: usize, g: usize, amount: f64) -> f64 {
        let held = self.settlements[s].market_cash.max(0.0);
        let due = self.give(s, g, amount);
        if self.config.market.unpaid != Unpaid::Consign || due <= held {
            return due;
        }
        // The rest is written down as owed.
        self.settlements[s].market_cash += due - held;
        self.settlements[s].sites[w].owed += due - held;
        held
    }

    /// The market pays what it owes, each in proportion, as far as its coin
    /// goes.
    fn settle_consignments(&mut self, s: usize) {
        let town = &mut self.settlements[s];
        let owed: f64 = town.sites.iter().map(|w| w.owed).sum();
        // Only what the dealers hold beyond their working coin: were the till
        // emptied here, traders coming later in the day could sell nothing.
        let spare = town.market_cash - town.market_float;
        if owed <= 0.0 || spare <= 0.0 {
            return;
        }
        let share = (spare / owed).min(1.0);
        for site in &mut town.sites {
            let paid = site.owed * share;
            site.owed -= paid;
            site.cash += paid;
            town.market_cash -= paid;
        }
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

    fn prices(&self, town: usize) -> Vec<f64> {
        (0..self.config.goods.len()).map(|g| self.price(town, g)).collect()
    }

    /// Updates what a trader knows from where they stand.
    fn learn(&mut self, i: usize, here: usize) {
        let day = self.day;
        for k in 0..self.traders[i].known.len() {
            let town = self.traders[i].known[k].0;
            let fresh = if town == here || self.config.market.instant_news {
                Report { prices: self.prices(town).into(), stocks: self.settlements[town].stock.as_slice().into(), day }
            } else if self.gossip[here][town].day > self.traders[i].known[k].1.day {
                self.gossip[here][town].clone()
            } else {
                continue;
            };
            self.traders[i].known[k].1 = fresh;
        }
    }

    fn depart(&mut self, i: usize, from: usize, to: usize) {
        let mode = self.traders[i].mode;
        if let Some(route) = self.routes[mode].get(from, to) {
            let transport = &self.config.transports[mode];
            // Boats and trains wear no road.
            if !transport.quay && transport.needs.is_none() {
                for &tile in &route.path {
                    self.map.traffic[tile] += 1.0;
                }
            }
            self.traders[i].place = Place::Road { from, to, left: route.days };
        }
    }

    /// For each destination and good: what would a full load earn per day,
    /// allowing for what spoils on the way and for the load's own effect on
    /// the price? Returns (profit per day, town, good, worth per unit).
    fn options<'a>(
        &'a self,
        here: usize,
        mode: usize,
        cash: f64,
        news: impl Iterator<Item = (usize, &'a Report)>,
    ) -> Vec<(f64, usize, usize, f64)> {
        let transport = &self.config.transports[mode];
        let toll = self.config.market.toll;
        let mut options = Vec::new();
        // The same whichever way the trader goes.
        let asking: Vec<f64> = (0..self.config.goods.len()).map(|g| self.asking(here, g)).collect();
        for (to, there) in news {
            let Some((days, span)) = self.routes[mode].get(here, to).map(|r| (r.days, self.span(r))) else { continue };
            // The chance of arriving with the load.
            let safe = self.safe_over(self.peril(mode, here, to), days, span);
            let trip_cost = span * transport.cost_per_day;
            for (g, good) in self.config.goods.iter().enumerate() {
                let price = asking[g];
                let fetched = there.prices[g] * self.bid() * CAUTION;
                // Little spoils on the way at best, so a spread that does not
                // pay even so is not worth a closer look.
                if (fetched - toll) * safe <= price {
                    continue;
                }
                let affordable = (cash - trip_cost).max(0.0) / price;
                let units = (transport.capacity / good.bulk)
                    .min(affordable)
                    .min(self.for_sale(here, g))
                    .min(self.to_spare(here, to, g));
                let survive = (1.0 - good.spoil).powi(days as i32);
                // Not worth working out if even the price as heard is too low.
                if (fetched - toll) * survive * safe <= price {
                    continue;
                }
                // A big load in a small market fetches less.
                let worth = (fetched * self.glut(to, g, there, units * survive) - toll) * survive * safe;
                let lay = self.laytime(mode, here, to, units * good.bulk);
                let profit = (worth - price) * units - trip_cost - lay * self.resting(mode);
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
    fn safe_over(&self, peril: f64, days: u32, span: f64) -> f64 {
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
    fn average_offtake(&mut self) {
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
        self.learn(i, here);
        let goods = self.config.goods.len();
        let prices = self.prices(here);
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
        let options = self.options(here, mode, cash, self.traders[i].known.iter().map(|k| (k.0, &k.1)));

        // Traders differ: the better an option, the likelier it is picked.
        if let Some((_, to, g, worth)) = self.pick(&options) {
            if !self.claim(i, here) {
                return; // No room to load today.
            }
            let trip_cost = self.routes[mode].get(here, to).map_or(0.0, |r| self.span(r)) * daily;
            if self.take_aboard(i, here, to, g, worth, trip_cost, trip_cost) {
                return;
            }
        }

        let here_now = Report { prices: prices.as_slice().into(), stocks: self.settlements[here].stock.as_slice().into(), day: self.day };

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
                let sell = sell * self.glut(here, g, &here_now, units * survive);
                let lay = self.laytime(mode, from, here, units * good.bulk);
                let profit = ((sell - toll) * survive * safe - buy) * units - 2.0 * trip_cost - lay * self.resting(mode);
                let rate = profit / (2.0 * span + lay);
                if rate > fetch.map_or(0.0, |f| f.0) {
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
            self.set_out(i, here, to);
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
            // A load too large for the day keeps them here until it is in.
            let day = self.handled_in_a_day(self.traders[i].mode, here);
            if day > 0.0 {
                self.traders[i].handling += laden;
                if self.traders[i].handling > day {
                    self.traders[i].handling -= day;
                    self.traders[i].bound = Some(to);
                    return true;
                }
                self.traders[i].handling = 0.0;
            }
            self.set_out(i, here, to);
            return true;
        }
        // Not worth it after all: hand the goods back.
        self.settlements[here].stock[g] += bought - stored;
        self.settlements[here].market_cash -= spent - owed;
        self.settlements[here].merchants.stock.get_mut(g).map(|held| *held += stored);
        false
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
        let mut fleet = vec![0; self.config.transports.len()];
        for t in &self.traders {
            fleet[t.mode] += 1;
        }
        for (g, amount, _) in self.traders.iter().flat_map(Trader::lots) {
            carried[g] += amount;
        }
        let day = Day {
            price: Prices { flat: (0..towns * goods).map(|i| self.price(i / goods, i % goods)).collect(), goods },
            fed: self.settlements.iter().map(|s| s.fed).collect(),
            supplied: self.settlements.iter().map(|s| s.supplied).collect(),
            population: self.settlements.iter().map(|s| s.population).collect(),
            household_cash: self.settlements.iter().map(|s| s.household_cash).collect(),
            on_road: self.traders.iter().filter(|t| matches!(t.place, Place::Road { .. })).count(),
            carried,
            queued: self.settlements.iter().map(|s| s.queued).sum(),
            fleet,
        };
        self.history.push_back(day);
        if self.history.len() > HISTORY_DAYS {
            self.history.pop_front();
        }
    }
}

impl World {
    /// The cash a workshop keeps before paying out: enough for the inputs of
    /// what it has lately made, with room to make more.
    fn kept_back(&self, site: &Site) -> f64 {
        let size = site.capacity.min(site.made * self.config.market.reserve_output);
        reserve(&self.config, site.recipe, size)
    }
}

/// The coin a workshop just opened needs to buy inputs at half its room.
pub(crate) fn opening_stake(config: &Config, recipe: usize, capacity: f64) -> f64 {
    reserve(config, recipe, capacity * 0.5)
}

/// The cash a workshop holds back from wages, so that it can still buy inputs
/// when they are dear.
fn reserve(config: &Config, recipe: usize, capacity: f64) -> f64 {
    let inputs: f64 = config.recipes[recipe]
        .inputs
        .iter()
        .map(|(name, amount)| config.good_index(name).map_or(0.0, |g| config.goods[g].base_price) * amount)
        .sum();
    config.market.workshop_cash + INPUT_DAYS * inputs * capacity
}

/// What households and workshops in a town use of each good in a day.
fn daily_use(config: &Config, population: u32, houses: f64, works: &[(usize, f64)], taste: &[f64]) -> Vec<f64> {
    let meals: f64 = config.tiers.iter().map(|t| t.share * t.meals).sum::<f64>() * f64::from(population);
    let foods = config.goods.iter().filter(|g| g.food > 0.0).count().max(1) as f64;
    // Each food gets a small share whether or not it is eaten, so that a town
    // can come to want what it has never had. The rest follows what it eats.
    let novelty = config.market.novelty_share.min(1.0 / foods);
    config
        .goods
        .iter()
        .enumerate()
        .map(|(g, good)| {
            let eaten = taste.get(g).copied().unwrap_or(1.0 / foods);
            let share = novelty + (1.0 - novelty * foods) * eaten;
            let mut daily = if good.food > 0.0 { meals * share / good.food } else { 0.0 };
            for tier in &config.tiers {
                let each = tier.goods.get(&good.name).copied().unwrap_or(0.0);
                daily += f64::from(population) * tier.share * each;
            }
            // What keeping the houses up takes.
            for h in config.services.iter().filter_map(|x| x.houses.as_ref()) {
                let needed = f64::from(population) / config.people.house_size;
                // New building is spread over about a month.
                let short = (needed - houses).max(0.0) / (config.people.review_days as f64);
                daily += h.materials.get(&good.name).copied().unwrap_or(0.0) * (h.upkeep * houses.min(needed) + h.build * short);
            }
            for &(recipe, capacity) in works {
                daily += config.recipes[recipe].inputs.get(&good.name).copied().unwrap_or(0.0) * capacity;
            }
            daily
        })
        .collect()
}

/// The stock a market aims to hold at the start: some days of local demand.
fn targets(config: &Config, population: u32, works: &[(usize, f64)]) -> Vec<f64> {
    // A town opens with the houses it needs.
    let houses = f64::from(population) / config.people.house_size;
    let daily = daily_use(config, population, houses, works, &[]);
    daily.into_iter().enumerate().map(|(g, d)| (d * stock_days(config, g)).max(config.market.min_stock)).collect()
}

/// Days of use a market aims to hold: no longer than the good keeps.
pub(crate) fn stock_days(config: &Config, g: usize) -> f64 {
    let keeps = config.market.shelf_lives / config.goods[g].spoil.max(1e-9);
    config.market.stock_days.min(keeps)
}

#[cfg(test)]
mod shared_budget {
    use super::*;

    /// Units of tools a town buys in a day when its households are short of
    /// coin and the goods before them in the alphabet are dear.
    fn tools_bought(share: bool) -> f64 {
        let mut c = Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap();
        c.market.share_goods_budget = share;
        let mut w = World::new(c);
        let s = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).max_by_key(|&s| w.settlements[s].population).unwrap();
        let good = |w: &World, name: &str| w.config.good_index(name).unwrap();
        let (tools, cloth, grain) = (good(&w, "tools"), good(&w, "cloth"), good(&w, "grain"));
        // Plenty of everything to buy, but cloth scarce and so dear.
        for g in 0..w.config.goods.len() {
            w.settlements[s].stock[g] = w.settlements[s].target[g].max(1000.0);
        }
        let people = f64::from(w.settlements[s].population);
        w.settlements[s].stock[cloth] = 0.05 * people;
        let coin = 0.6 * people;
        w.settlements[s].household_cash = coin;
        for group in &mut w.settlements[s].groups {
            group.purse = coin * group.people / people;
            // Meals come from their own barns, so the coin is for goods.
            group.kept = (grain, 10.0 * people);
        }
        let before = w.totals.eaten[tools];
        w.consume(s);
        w.totals.eaten[tools] - before
    }

    #[test]
    fn a_tight_budget_still_reaches_the_last_good() {
        let (alone, shared) = (tools_bought(false), tools_bought(true));
        assert!(shared > alone * 1.2 && shared > 0.0, "{shared} shared, {alone} in turn");
    }
}

#[cfg(test)]
mod tithe {
    use super::*;

    #[test]
    fn only_the_land_pays_tithe() {
        let w = World::new(Config::parse(include_str!("../../../packs/northern_1400.toml")).unwrap());
        let share = w.config.ownership.as_ref().unwrap().capital_share;
        let of = |land: bool| {
            (0..w.settlements.len())
                .filter(|&s| w.settlements[s].outside.is_none())
                .flat_map(|s| (0..w.settlements[s].sites.len()).map(move |k| (s, k)))
                .find(|&(s, k)| !w.config.recipes[w.settlements[s].sites[k].recipe].land.is_empty() == land)
                .map(|(s, k)| w.owners_share_of(s, k))
                .unwrap()
        };
        assert!((of(false) - share).abs() < 1e-12, "a craft pays no tithe: {}", of(false));
        assert!(of(true) < share, "land still pays rent: {}", of(true));
    }
}
