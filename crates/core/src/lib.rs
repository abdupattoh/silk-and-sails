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
pub mod history;
pub mod ledger;
mod books;
mod crown;
mod hazard;
mod invest;
mod founding;
pub mod log;
pub mod map;
mod opening;
mod outside;
mod people;
mod store;
mod shops;
mod land;
pub mod measures;
mod merchants;
mod production;
mod provision;
mod trader;
pub use opening::Founding;
use serde::{Deserialize, Serialize};
use opening::*;
use production::*;
pub use land::{Farmstead, Holding};
pub use merchants::Merchants;
pub use provision::{Carrier, Shipment};
mod works;
mod kit;
pub mod snap;
pub mod save;
mod labour;
mod market;
pub use labour::Group;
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

#[derive(Clone, Debug, Deserialize, Serialize)]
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
    /// Share of its hands who are farm people working at home in winter.
    pub(crate) lent: f64,
    /// Owners of other places who paid for part of it: where, and their share
    /// of what its owners earn.
    pub(crate) backers: Vec<(usize, f64)>,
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

    /// Notes that owners in another place put this part into all it is worth.
    pub(crate) fn back(&mut self, from: usize, part: f64) {
        self.backers.iter_mut().for_each(|b| b.1 *= 1.0 - part);
        match self.backers.iter_mut().find(|b| b.0 == from) {
            Some(b) => b.1 += part,
            None => self.backers.push((from, part)),
        }
    }

    pub(crate) fn absorb(&mut self, other: Site) {
        // Each has its backers still, for its part of the whole.
        let part = other.capacity / (self.capacity + other.capacity).max(1e-9);
        self.backers.iter_mut().for_each(|b| b.1 *= 1.0 - part);
        for (from, share) in other.backers {
            match self.backers.iter_mut().find(|b| b.0 == from) {
                Some(b) => b.1 += share * part,
                None => self.backers.push((from, share * part)),
            }
        }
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

#[derive(Clone, Debug, Deserialize, Serialize)]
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
    /// What a day's pay buys here, in meals a head a day, over some years.
    /// Kept only where births go by it; 0 before the first reading.
    pub living: f64,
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
    /// What a good made here but used by nobody here fetches over the sea, all
    /// costs off, against its base price. Empty or 0 where that is not so.
    #[serde(default)]
    fetches: Vec<f64>,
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
    /// Share of meals lately eaten of the growers' own, with `stock_for_buyers`.
    pub at_home: f64,
    pub sites: Vec<Site>,
    /// Loads the market and the harbour can handle in a day.
    pub stalls: u32,
    pub berths: u32,
    /// Stalls and berths the town's size last called for.
    pub(crate) laid_out: (u32, u32),
    /// What its dealers have earned since last counted.
    pub(crate) dealt: f64,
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
            living: 0.0,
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
            fetches: Vec::new(),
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
            at_home: 0.0,
            sites: Vec::new(),
            stalls: 0,
            berths: 0,
            laid_out: (0, 0),
            dealt: 0.0,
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

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub enum Place {
    At(usize),
    Road { from: usize, to: usize, left: u32 },
}

/// Figures that trading cannot change, worked out once for all the traders:
/// their turns move goods and coin, but no workshop's cash and nobody's post.
#[derive(Clone)]
struct Quiet {
    sites_cash: Vec<f64>,
    war_peril: Vec<f64>,
    unguarded: Vec<f64>,
    patrols: Vec<f64>,
}

/// How a town's stock of one good moves its price, with all that does not
/// change with the stock looked up once.
pub(crate) struct Curve {
    target: f64,
    held: f64,
    store_weighs: f64,
    elasticity: f64,
    least: f64,
    most: f64,
    full: f64,
    filling: f64,
    cap: f64,
    worthless: f64,
}

impl Curve {
    #[inline]
    fn scarcity(&self, stock: f64) -> f64 {
        let mut stock = stock.max(1e-6);
        // What the warehouses have room to sit on changes hands at the usual
        // price, so a great load can be gathered or landed without moving it.
        if stock > self.target {
            let laid_by = (stock - self.target).min(self.held);
            stock = (stock - self.held).max(self.target) + self.store_weighs * laid_by;
        }
        let ratio = self.target / stock;
        // The usual sensitivities need no general power, which is slow in a
        // browser: three quarters is two square roots.
        let scarce = if self.elasticity == 1.0 {
            ratio
        } else if self.elasticity == 0.75 {
            (ratio * ratio.sqrt()).sqrt()
        } else {
            ratio.powf(self.elasticity)
        }
        .clamp(self.least, self.most);
        // A market cannot use a mountain of anything.
        let room = (self.full - stock / self.target) / self.filling;
        (scarce * room.clamp(0.0, 1.0)).min(self.cap).max(self.worthless)
    }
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

#[derive(Clone, Debug, Deserialize, Serialize)]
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
    /// Goods carried for others for pay: the chief one and the bulk of all.
    pub freight: Option<(usize, f64)>,
    /// Bulk still to be loaded or unloaded, while they wait where they are.
    pub handling: f64,
    /// Where they will set out for once loaded.
    pub(crate) bound: Option<usize>,
    /// The towns this trader works among, and what they last heard of each.
    /// A short list keeps the cost per trader flat as the world grows.
    #[serde(skip)]
    pub known: Vec<(usize, Report)>,
    /// Has given up the trade. The place is kept, so that the others keep
    /// their numbers, and is the next newcomer's.
    pub retired: bool,
    /// Coin, load and vehicle when last judged, the day of that, and what has
    /// been spent on themselves since.
    pub(crate) mark: f64,
    pub(crate) marked: u64,
    pub(crate) spent: f64,
    /// What a full hold of the last good bought would have cost.
    pub(crate) full_hold: f64,
}

/// Where owners' coin comes from, for measuring.
#[derive(Clone, Copy, Debug)]
pub enum From {
    Land,
    Works,
    Market,
    Carriers,
    Merchants,
    Interest,
    /// What is paid for vehicles, or brought home by who gives up.
    Vehicles,
}

impl From {
    pub const NAMES: [&'static str; 7] = ["rent and profit of land", "profit of workshops", "markets", "carriers", "merchants", "interest", "vehicles"];
}

impl Trader {
    /// The chief good aboard, their own or others', if any.
    pub fn carries(&self) -> Option<usize> {
        self.cargo.or(self.freight).map(|c| c.0)
    }

    /// Coin it has given to the owners of towns since its worth was last taken.
    pub fn treats(&self) -> f64 {
        self.spent
    }

    /// Bulk aboard that is others' goods.
    pub fn freight_bulk(&self) -> f64 {
        self.freight.map_or(0.0, |f| f.1)
    }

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
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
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

#[derive(Clone, Debug, Deserialize, Serialize)]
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
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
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
#[derive(Clone, Debug, Deserialize, Serialize)]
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
    /// What came to owners since the start, less their losses, by `From`.
    pub owners_from: [f64; From::NAMES.len()],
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
    /// Coin lent abroad since then, less what came back.
    #[serde(default)]
    pub lent_abroad: f64,
}

/// What the world makes in a year at usual prices, net of what is worked up and
/// what rots: in its first year, and lately, smoothed over about five.
#[derive(Clone, Copy, Default, Deserialize, Serialize)]
struct Output {
    first: f64,
    lately: f64,
    /// The running total when this year began, and the day it did.
    before: f64,
    since: u64,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct World {
    pub config: Config,
    /// Units made since the start, by kind of workshop.
    pub made_by: Vec<f64>,
    pub map: Map,
    /// One table of routes per transport.
    #[serde(skip)]
    pub routes: Vec<Routes>,
    /// The only places that may trade abroad, if the law names them.
    pub(crate) legal: Option<Vec<usize>>,
    /// beats[mode][town]: the towns a trader based there would work among.
    beats: Vec<Vec<Vec<usize>>>,
    pub day: u64,
    pub settlements: Vec<Settlement>,
    pub traders: Vec<Trader>,
    /// gossip[a][b] is the freshest news market `a` has of market `b`.
    #[serde(skip)]
    pub gossip: Vec<Vec<Report>>,
    pub totals: Totals,
    /// Who came, unloaded and loaded on the last day, for watching.
    pub moves: Vec<Move>,
    #[serde(skip)]
    pub history: VecDeque<Day>,
    /// Figures kept every `snap_days`, for the long view.
    #[serde(skip)]
    pub snaps: VecDeque<snap::Snap>,
    /// Days between them: `snap::SNAP_DAYS` at first, doubled as years pile up.
    pub snap_days: u64,
    /// The order traders act in, kept to be filled again each day.
    #[serde(skip)]
    order: Vec<usize>,
    /// Sampled tables for analysis, when switched on.
    #[serde(skip)]
    pub log: Option<Log>,
    /// Coin collected and not yet spent.
    pub treasury: f64,
    pub lords: Vec<Lord>,
    pub troubles: Vec<Trouble>,
    /// The first and last day of every war so far, for the charts.
    pub wars: Vec<[u64; 2]>,
    /// Until when a town that has had a catching sickness is spared it.
    spared: std::collections::BTreeMap<(usize, usize), u64>,
    /// Where a wave of sickness has yet to strike: the day, which kind, the
    /// place, and the town it began in.
    due: Vec<(u64, usize, usize, usize)>,
    /// People at the start, against which more coin is struck.
    first_people: u32,
    output: Output,
    /// Set only while the traders act.
    #[serde(skip)]
    quiet: Option<Quiet>,
    /// The year that the tiers' dated wants were last set for.
    #[serde(skip)]
    wants_of: Option<i64>,
    /// What a town's workshops hold in coin, while its people eat and shop:
    /// that moves none of it. The town, and the sum.
    #[serde(skip)]
    tills: Option<(usize, f64)>,
    /// Keeps no days and no figures for the charts, for runs that nobody looks
    /// at. Nothing else goes by them.
    pub headless: bool,
    /// Food ordered by the large towns and not yet arrived.
    pub shipments: Vec<Shipment>,
    /// What each town's land yields it.
    pub holdings: Vec<Holding>,
    /// Farm hands on each tile of a town's ground in the first year, and last
    /// for all towns together. Empty until that year is over.
    pub(crate) first_hands: Vec<Vec<f64>>,
    /// Days from each tile to the town that holds it.
    tile_days: Vec<f64>,
    pub news: Vec<News>,
    pub robberies: u32,
    rng: Rng,
    /// A separate stream, so that switching troubles off changes nothing else.
    luck: u64,
}

impl World {
    /// The town's coin as a price factor. It moves what people buy for
    /// themselves; a dealer's price for the rest is the same in rich and poor
    /// towns, or they would trade it back and forth.
    pub fn wealth(&self, s: usize, g: usize) -> f64 {
        self.wealth_at(s, g, self.money_level(s))
    }

    /// The same where the town's `money_level` is known.
    fn wealth_at(&self, s: usize, g: usize, level: f64) -> f64 {
        if let Some(k) = self.settlements[s].outside {
            self.abroad_price(k, g) * level
        } else if self.settlements[s].used[g] && !self.settlements[s].abroad_only.get(g).copied().unwrap_or(false) {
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
        self.curve(s, g).scarcity(stock)
    }

    /// What a good's price here depends on besides the stock.
    fn curve(&self, s: usize, g: usize) -> Curve {
        let (town, m) = (&self.settlements[s], &self.config.market);
        let (target, held) = (town.target[g], town.held[g]);
        Curve {
            target,
            held,
            store_weighs: m.store_weighs,
            elasticity: m.price_elasticity,
            least: m.scarcity_min,
            most: m.scarcity_max,
            full: m.glut_full,
            filling: m.glut_full - m.glut_from,
            // A maker's market is never desperate for its own product.
            cap: match (town.used[g], town.made_here[g]) {
                // The price of the day is known, and nobody there pays more.
                (true, _) if town.outside.is_some() && self.only_buys(s, g) => 1.0,
                (true, _) => f64::INFINITY,
                (false, made) => town.fetches.get(g).copied().unwrap_or(0.0).max(if made { m.makers_price } else { 0.0 }),
            },
            worthless: m.worthless_price,
        }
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
            // What they owe abroad takes no coin out of the town.
            + if self.config.merchants.as_ref().is_some_and(|m| m.trade_credit > 0.0) { town.merchants.cash.max(0.0) } else { town.merchants.cash }
            + match (&self.quiet, self.tills) {
                (Some(q), _) => q.sites_cash[s],
                (None, Some((town, sum))) if town == s => sum,
                _ => self.sites_cash(s),
            };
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
            + self.freight_due()
    }

    /// Others' goods that a trader carries: good and amount.
    pub fn freight_of(&self, i: usize) -> impl Iterator<Item = (usize, f64)> + '_ {
        self.shipments.iter().filter(move |x| x.by == Carrier::Trader(i)).map(|x| (x.good, x.amount))
    }

    /// Coin put by to pay for freight that has not been delivered.
    pub fn freight_due(&self) -> f64 {
        self.shipments.iter().map(|x| x.fee).sum()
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
            war_peril: towns.clone().map(|s| self.war_peril(s)).collect(),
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
        let year = self.year();
        if self.wants_of != Some(year) {
            self.config.date_wants(year);
            self.wants_of = Some(year);
        }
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
                self.tills = Some((s, self.sites_cash(s)));
                self.consume(s);
                self.tills = None;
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
        if !self.headless {
            self.record();
            if self.day.is_multiple_of(self.snap_days) {
                self.keep_snap();
            }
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

