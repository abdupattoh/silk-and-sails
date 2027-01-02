//! Era packs: everything specific to a period, loaded from a TOML file.
//! Unknown keys and dangling names are errors, so mistakes fail at load.

use crate::map::Terrain;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Which pictures a world is drawn with. It changes nothing in the simulation.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, default)]
pub struct Scenery {
    /// The culture's asset set, a file in assets/.
    pub assets: String,
    /// The year the world starts in.
    pub year: i64,
}

impl Default for Scenery {
    fn default() -> Self {
        Scenery { assets: "central_europe".into(), year: 1400 }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Why this pack, region or trial has the values it has, by setting. What a
    /// setting means anywhere is in docs/settings_guide.toml.
    #[serde(default)]
    pub notes: BTreeMap<String, String>,
    /// Laws and customs that override the market. All off by default.
    #[serde(default)]
    pub policies: Policies,
    pub name: String,
    pub seed: u64,
    /// Seeds the events apart from the map, to see other fortunes on the same
    /// land. Left out, the seed serves for both.
    #[serde(default)]
    pub luck_seed: Option<u64>,
    #[serde(default)]
    pub style: Style,
    #[serde(default)]
    pub scenery: Scenery,
    /// What the figures stand for. Only the screen and the saved log use it.
    #[serde(default)]
    pub scale: Option<Scale>,
    pub map: MapConfig,
    #[serde(rename = "good")]
    pub goods: Vec<Good>,
    #[serde(rename = "recipe")]
    pub recipes: Vec<Recipe>,
    #[serde(rename = "tier")]
    pub tiers: Vec<Tier>,
    #[serde(rename = "transport")]
    pub transports: Vec<Transport>,
    pub traders: Traders,
    /// Public works, taken on in turn.
    #[serde(default, rename = "work")]
    pub works: Vec<Work>,
    pub market: Market,
    pub roads: Roads,
    pub people: People,
    pub founding: Founding,
    pub tax: Tax,
    pub elite: Elite,
    pub seasons: Seasons,
    pub bandits: Bandits,
    pub labour: Labour,
    /// Who owns land and capital. Without it, each trade keeps all it earns.
    #[serde(default)]
    pub ownership: Option<Ownership>,
    /// Coin grows with people. Without it, the same coin goes ever further.
    #[serde(default)]
    pub mint: Option<Mint>,
    /// Haulage from the land, and each tile worked by one town. Without it every
    /// town counts all the land in its square and carries nothing.
    #[serde(default)]
    pub haulage: Option<Haulage>,
    /// Merchants with warehouses. Without them nobody holds goods against a
    /// lean season.
    #[serde(default)]
    pub merchants: Option<Dealing>,
    /// Large towns order their food ahead. Without it, only carriers bring any.
    #[serde(default)]
    pub provision: Option<Provision>,
    /// What owners build with spare coin. Without it, they build nothing.
    #[serde(default)]
    pub investment: Option<Investment>,
    /// Going where work pays better. It takes the place of `people.town_pull`.
    #[serde(default)]
    pub moving: Option<Moving>,
    /// What is done in the villages about a place and not in a town. Without it,
    /// all who do not work the land live in the town itself.
    #[serde(default)]
    pub countryside: Option<Countryside>,
    /// What the realm pays for where it sits. Without it, all it takes goes to
    /// relief and the lords.
    #[serde(default)]
    pub crown: Option<Crown>,
    /// Work that is bought on the spot and cannot be stored or carried.
    #[serde(rename = "service", default)]
    pub services: Vec<Service>,
    #[serde(rename = "store")]
    pub stores: Vec<Store>,
    #[serde(rename = "event", default)]
    pub events: Vec<Event>,
    /// Markets beyond the map, reached by sea.
    #[serde(rename = "outside", default)]
    pub outside: Vec<Outside>,
}

/// A market beyond the map.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Outside {
    pub name: String,
    /// Coin it can pay out beyond what has come back to it.
    pub credit: f64,
    /// Days of sailing beyond the edge of the map.
    #[serde(default)]
    pub days_away: u32,
    /// What it wants, offers and will take in coin grows as our own people
    /// grow past their first number.
    #[serde(default)]
    pub scale_with_people: bool,
    /// It settles each day's trade with the rest of the world: what it is short
    /// comes to it from beyond, and what it has over goes there, so that it
    /// never runs out of coin. Without it, it has its `credit` and no more.
    #[serde(default)]
    pub settles: bool,
    /// It makes or uses more in a day the further its stock is from what it
    /// aims to hold: 1 doubles the day's amount where stock is at half its
    /// aim. Never above four times. 0 keeps to `daily`.
    #[serde(default)]
    pub elastic_supply: f64,
    /// It sells to us until it holds this many times its credit in coin.
    #[serde(default = "coin_most")]
    pub coin_most: f64,
    /// Years of war, the first and the last, and what this market then buys
    /// and sells against its usual day.
    #[serde(default)]
    pub wars: Vec<(i64, i64, f64, f64)>,
    /// The part of the freight on merchants' cargoes to and from here that is
    /// earned by ships of other lands, by year, in a straight line between.
    #[serde(default)]
    pub foreign_ships: Vec<(i64, f64)>,
    pub goods: BTreeMap<String, Offer>,
}

fn coin_most() -> f64 {
    2.0
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    /// Against the good's base price: above 1 it is wanted there, below 1 it
    /// is cheap there.
    pub price: f64,
    /// The same by year, `[[1784, 3.4], [1832, 0.56]]`, in place of `price`.
    #[serde(default)]
    pub price_by_year: Vec<(i64, f64)>,
    /// Units a day it can make or use.
    pub daily: f64,
    /// Units a day by year, `[[1760, 4.2], [1800, 83.0]]`, in place of `daily`:
    /// even growth from one reading to the next, and level outside them.
    /// These are for our land as history had it, and never follow our people.
    #[serde(default)]
    pub daily_by_year: Vec<(i64, f64)>,
    /// Traded there from this year on; 0: from the first.
    #[serde(default)]
    pub from_year: i64,
    /// And no longer once this year begins; 0: for good.
    #[serde(default)]
    pub until_year: i64,
    /// Wars as they fall on this good: first year, last year, and how many
    /// times its usual day is dealt in.
    #[serde(skip)]
    pub(crate) wars: Vec<(i64, i64, f64)>,
}

impl Offer {
    pub fn open_in(&self, year: i64) -> bool {
        within(self.from_year, self.until_year, year)
    }

    /// Units a day in a year, where the market deals in `times` its `daily`.
    pub fn a_day(&self, year: i64, times: f64) -> f64 {
        let war: f64 = self.wars.iter().filter(|w| (w.0..=w.1).contains(&year)).map(|w| w.2).product();
        evenly(&self.daily_by_year, year).unwrap_or(self.daily * times) * war
    }

    /// What a unit fetches there in a year, against the good's base price.
    pub fn price_in(&self, year: i64) -> f64 {
        evenly(&self.price_by_year, year).unwrap_or(self.price)
    }
}

/// A dated figure in a year: even growth or fall from one reading to the next,
/// as much a year in proportion, and level outside them. None without readings.
fn evenly(dated: &[(i64, f64)], year: i64) -> Option<f64> {
    let &(first, start) = dated.first()?;
    if year <= first {
        return Some(start);
    }
    for pair in dated.windows(2) {
        let ((from, a), (to, b)) = (pair[0], pair[1]);
        if year < to {
            return Some(a * (b / a).powf((year - from) as f64 / (to - from) as f64));
        }
    }
    dated.last().map(|x| x.1)
}

/// What dated readings give for a year: a straight line from one to the next, and
/// level outside them.
pub(crate) fn by_line(dated: &[(i64, f64)], year: i64) -> Option<f64> {
    let &(first, start) = dated.first()?;
    if year <= first {
        return Some(start);
    }
    for pair in dated.windows(2) {
        let ((from, a), (to, b)) = (pair[0], pair[1]);
        if year < to {
            return Some(a + (b - a) * (year - from) as f64 / (to - from) as f64);
        }
    }
    dated.last().map(|x| x.1)
}

impl Ownership {
    /// The share of what land earns that goes as tithe and great owners' rent.
    pub fn tithe_in(&self, year: i64) -> f64 {
        by_line(&self.tithe_by_year, year).unwrap_or(self.tithe)
    }
}

/// Whether a year lies from the one up to the other, 0 being no bound.
pub(crate) fn within(from: i64, until: i64, year: i64) -> bool {
    (from == 0 || year >= from) && (until == 0 || year < until)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MapConfig {
    pub width: usize,
    pub height: usize,
    pub km_per_tile: f64,
    pub settlements: usize,
    pub population: [u32; 2],
    /// No town is put where the land about it gives fewer meals a day than
    /// this many for each person of the smallest town. 0 sites them anywhere.
    #[serde(default)]
    pub food_land: f64,
    /// Judge that by the year round, winter and all, not by midsummer.
    #[serde(default)]
    pub winter_food: bool,
    /// Kinds of town by size, largest first. Without any, sizes run evenly
    /// over `population`; with them, their counts add to `settlements`.
    #[serde(default, rename = "rank")]
    pub ranks: Vec<Rank>,
    /// Improvements, by name, that every workshop opens with: what had long been
    /// known by the year the world begins.
    #[serde(default)]
    pub opens_with: Vec<String>,
    /// What the towns are called, in the order they are founded.
    #[serde(default)]
    pub names: Vec<String>,
    /// The lie of the land.
    #[serde(default)]
    pub terrain: Land,
}

/// How a region's land is shaped. Left out, it is the low northern coast the
/// first packs were made for.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, default)]
pub struct Land {
    /// Share of the width that is sea to the west, on average, and of the
    /// height to the south.
    pub sea_west: f64,
    pub sea_south: f64,
    /// Heights, from 0 to 1, above which land is hills and mountain.
    pub hills: f64,
    pub mountains: f64,
    /// Forest grows where the wood noise is above this: lower is more wooded.
    pub forest_from: f64,
    /// Share of the inland given to lakes, roughly.
    pub lakes: f64,
    pub rivers: usize,
    /// The low ground near any water is farmed, and ports are sited by fields.
    pub cleared_shores: bool,
}

impl Default for Land {
    fn default() -> Land {
        Land { sea_west: 0.18, sea_south: 0.0, hills: 0.63, mountains: 0.82, forest_from: 0.62, lakes: 0.0, rivers: 3, cleared_shores: false }
    }
}

impl MapConfig {
    /// How many places open as towns: all but those of the smallest rank. They
    /// are the first of the world's places. Without ranks, none.
    pub fn towns_at_opening(&self) -> usize {
        // By the lower end: a large village may open larger than a small town.
        let smallest = self.ranks.iter().map(|r| r.population[0]).min().unwrap_or(0);
        self.ranks.iter().filter(|r| r.population[0] > smallest).map(|r| r.count).sum()
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Rank {
    pub name: String,
    pub count: usize,
    pub population: [u32; 2],
    /// Takes the sites with most water about them before others choose.
    #[serde(default)]
    pub port: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scale {
    /// Real people for each one in the model.
    pub people_per_head: f64,
    /// Kilos a unit of bulk weighs.
    pub bulk_kg: f64,
    /// Pence of its day that a coin is worth, for telling sums in pounds. It
    /// changes nothing in the world. Left out, sums are told in coin.
    #[serde(default)]
    pub pence_per_coin: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Good {
    pub name: String,
    pub base_price: f64,
    pub spoil: f64,
    #[serde(default = "one")]
    pub bulk: f64,
    /// Meals per unit; 0 if not food.
    #[serde(default)]
    pub food: f64,
    /// Not eaten in Lent.
    #[serde(default)]
    pub meat: bool,
    /// The most of their meals its own growers take from it, where they eat of
    /// their own (`market.own_food`). A herdsman does not live on cheese alone.
    #[serde(default = "one")]
    pub own_share: f64,
    pub color: String,
    /// Looked up once, when the pack is read.
    #[serde(skip)]
    pub(crate) store: usize,
    /// The drawing shown for it on the map when zoomed in.
    #[serde(default)]
    pub icon: Icon,
    /// What the trade of the day counted it in. It changes only what is shown.
    pub measure: Option<Measure>,
    /// What it stands for, in a sentence or two, with what else is counted in
    /// it. It changes only what is shown.
    #[serde(default)]
    pub about: String,
}

/// A historical measure, such as a barrel or a piece of cloth.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Measure {
    pub one: String,
    pub many: String,
    pub kg: f64,
}

/// How a trade's buildings are drawn. It changes nothing in the model.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Look {
    #[default]
    Workshop,
    Farm,
    Bakery,
    Fishery,
    Saltpan,
    Salter,
    Pasture,
    Weaver,
    Trapper,
    Woodcutter,
    Mine,
    Furnace,
    Smithy,
}

/// What a pack's houses are built of.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    #[default]
    Timber,
    Brick,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Icon {
    #[default]
    Lump,
    Sheaf,
    Loaf,
    Fish,
    Crystal,
    Barrel,
    Fleece,
    Bolt,
    Pelt,
    Tool,
    Log,
}

fn a_fifth() -> f64 {
    0.2
}

fn a_month() -> u64 {
    30
}

fn two() -> f64 {
    2.0
}

fn ten() -> f64 {
    10.0
}

fn twenty() -> u32 {
    20
}

fn one() -> f64 {
    1.0
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub name: String,
    pub output: String,
    #[serde(default)]
    pub inputs: BTreeMap<String, f64>,
    /// Other goods the same work yields, in units for each unit of output.
    #[serde(default)]
    pub byproducts: BTreeMap<String, f64>,
    /// Inputs another good can stand in for: the good, and how many of its
    /// units do for one.
    #[serde(default)]
    pub substitutes: BTreeMap<String, (String, f64)>,
    #[serde(skip)]
    pub(crate) byproduct_ids: Vec<(usize, f64)>,
    /// For each of `input_ids`, what may stand in and at what rate.
    #[serde(skip)]
    pub(crate) substitute_ids: Vec<Option<(usize, f64)>>,
    /// Output per nearby tile; empty for crafts that need no land.
    #[serde(default)]
    pub land: BTreeMap<Terrain, f64>,
    /// Share of summer output still made in the depth of winter.
    #[serde(default = "one")]
    pub winter: f64,
    /// Done at home by country people while their fields rest, as spinning was,
    /// if `labour.cottage` lets them.
    #[serde(default)]
    pub cottage: bool,
    /// The most a town can work, per head of everyone in it.
    /// No town smaller than this takes the trade up.
    #[serde(default)]
    pub min_people: u32,
    pub per_head: f64,
    /// Units one worker can make in a day.
    pub per_worker: f64,
    /// Days of full work the ground holds, on each tile it is worked from.
    /// 0 never runs out.
    #[serde(default)]
    pub deposit: f64,
    /// Share of a day's full work that grows back each day on worked-out
    /// ground, as a coppiced wood does.
    #[serde(default)]
    pub regrow: f64,
    /// What those who do this work are called.
    #[serde(default)]
    pub workers: String,
    /// The tools its workers use, if any.
    #[serde(default)]
    pub kit: Option<Kit>,
    /// Improvements owners can pay for, taken in turn.
    #[serde(default)]
    pub upgrades: Vec<Upgrade>,
    /// The first calendar year anyone knows how to do it.
    #[serde(default)]
    pub from_year: i64,
    /// How its buildings are drawn.
    #[serde(default)]
    pub look: Look,
    /// Looked up once, when the pack is read.
    #[serde(skip)]
    pub(crate) output_id: usize,
    /// Inputs by good, in the order of their names.
    #[serde(skip)]
    pub(crate) input_ids: Vec<(usize, f64)>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Upgrade {
    pub name: String,
    /// The first year it can be had. Whether and where it then arrives is
    /// for owners to decide, by what it would repay them.
    #[serde(default)]
    pub from_year: i64,
    /// Added to output, as a share of the unimproved output.
    pub gain: f64,
    /// Coin for each unit of daily capacity, in days of the output's usual
    /// price, and the materials for each such unit.
    pub cost_days: f64,
    #[serde(default)]
    pub materials: BTreeMap<String, f64>,
    #[serde(skip)]
    pub(crate) material_ids: Vec<(usize, f64)>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    pub good: String,
    /// Units a fully equipped worker holds.
    pub need: f64,
    /// Days a unit lasts in use.
    pub life_days: f64,
    /// Share of full output made with none.
    pub bare: f64,
    #[serde(skip)]
    pub(crate) good_id: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Tier {
    pub name: String,
    pub share: f64,
    pub means: f64,
    pub meals: f64,
    #[serde(default)]
    pub goods: BTreeMap<String, f64>,
    /// What is wanted of some of `goods` by year, in a straight line from one
    /// reading to the next, in place of the amount there.
    #[serde(default)]
    pub goods_by_year: BTreeMap<String, Vec<(i64, f64)>>,
    /// A wanted good that another meets as well, unit for unit: whichever is
    /// cheaper that day is bought.
    #[serde(default)]
    pub instead: BTreeMap<String, String>,
    /// Part of the day's meals taken as a particular food, though another is
    /// cheaper: it counts as food, not on top of it. Past `diet_dearer` times
    /// the cheapest meal, less is eaten for the same coin.
    #[serde(default)]
    pub diet: BTreeMap<String, f64>,
    /// How the coin left after food is shared out: weights by good, and
    /// "services". What one leaves over goes to the goods still short. Empty
    /// buys the goods in turn, and services with what is left.
    #[serde(default)]
    pub spend: BTreeMap<String, f64>,
    /// Looked up once, when the pack is read.
    #[serde(skip)]
    pub(crate) good_ids: Vec<(usize, f64)>,
    /// For each of `good_ids`, the good that may stand in.
    #[serde(skip)]
    pub(crate) swap_ids: Vec<Option<usize>>,
    #[serde(skip)]
    pub(crate) diet_ids: Vec<(usize, f64)>,
    /// Shares of `spend` in the order of `good_ids`, and for services.
    #[serde(skip)]
    pub(crate) spend_goods: Vec<f64>,
    #[serde(skip)]
    pub(crate) spend_services: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Transport {
    pub name: String,
    /// The first year a trader can buy one.
    #[serde(default)]
    pub from_year: i64,
    pub capacity: f64,
    pub km_per_day: f64,
    pub cost_per_day: f64,
    /// Share of that spent while it is loaded, unloaded or waits: a ship at the
    /// quay burns no coal.
    #[serde(default = "one")]
    pub at_rest: f64,
    pub price: f64,
    /// Share of traders who start with one.
    pub share: f64,
    /// Loads at a harbour rather than at the market gate.
    #[serde(default)]
    pub quay: bool,
    /// What a step down a river, or up it, costs against one on still water.
    #[serde(default = "one")]
    pub downstream: f64,
    #[serde(default = "one")]
    pub upstream: f64,
    /// Runs only between towns that have both built this work, as a railway
    /// does between stations.
    #[serde(default)]
    pub needs: Option<String>,
    /// Difficulty per terrain; terrain not listed cannot be crossed.
    pub cost: BTreeMap<Terrain, f64>,
    /// How it is drawn; left out, it is guessed from the rest.
    #[serde(default)]
    pub look: Option<Craft>,
}

/// The kinds of vehicle there are pictures of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Craft {
    Mule,
    Cart,
    Barge,
    SteamBarge,
    Sail,
    /// A three-masted ship, for the age before steam.
    Ship,
    Steam,
    Train,
}

impl Transport {
    pub fn craft(&self) -> Craft {
        self.look.unwrap_or(if self.quay {
            if self.cost.contains_key(&Terrain::Sea) { Craft::Sail } else { Craft::Barge }
        } else if self.needs.is_some() {
            Craft::Train
        } else if self.capacity >= 8.0 {
            Craft::Cart
        } else {
            Craft::Mule
        })
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Traders {
    pub count: usize,
    pub starting_cash: f64,
    pub markets_known: usize,
    /// Chance a day that a trader with nothing to do swaps a town on their
    /// round for one they have heard talk of.
    pub wander: f64,
    /// A trader will not sell below this share of what the load cost, but
    /// carries it on or waits. 0 sells at any price.
    #[serde(default)]
    pub sell_floor: f64,
    /// Days after which they sell at any price.
    #[serde(default)]
    pub patience_days: u64,
    /// Coin a trader starts with for each unit the vehicle carries, where
    /// that is more than `starting_cash`.
    #[serde(default = "ten")]
    pub capital_per_load: f64,
    /// A ship's master keeps, of what they earn, enough to fill the hold again
    /// with what they last bought, at what it cost, before the rest goes to the
    /// owners of the town they lie in.
    #[serde(default)]
    pub ships_keep_a_load: bool,
    /// Goods may go to and come from abroad only at this many harbours, the
    /// largest as the world opens. 0 leaves it to them all.
    #[serde(default)]
    pub legal_ports: usize,
    /// Coin that leaves a town's purses for its carriers as the world opens is
    /// taken off what its prices are measured against.
    #[serde(default)]
    pub stakes_leave_prices: bool,
    /// Carriers set up where there is a trade to be had and give up where
    /// there is none. Absent, their number stays `count`.
    pub grow: Option<Grow>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Grow {
    pub review_days: u64,
    /// A new carrier is staked where those of the town have been earning a
    /// living and enough more to repay vehicle and load within this.
    pub payback_days: f64,
    /// Each is judged on what it has made over this long, and gives up if that
    /// is less than a living.
    pub judged_days: u64,
    /// A living: meals a day, at the price of the cheapest food at home.
    pub living_meals: f64,
    /// Owners judge each kind of vehicle by itself, and may stake one of each at
    /// a review. Else one in all, whichever repays soonest for its price.
    #[serde(default)]
    pub each_kind: bool,
}

/// Ways worn by use. Traffic is land journeys over a tile, fading over time.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Roads {
    pub fade_per_day: f64,
    pub review_days: u64,
    pub track_traffic: f64,
    pub road_traffic: f64,
    /// Difficulty of a tile with a way, as a share of open country.
    pub track_cost: f64,
    pub road_cost: f64,
}

/// Births, deaths, moving and houses.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct People {
    pub births_per_year: f64,
    /// Births a year for what a day's pay buys: pairs of pay, in meals a head a
    /// day, and births, joined by straight lines and level past both ends. It
    /// takes the place of `births_per_year`. Left out: births do not ask pay.
    #[serde(default)]
    pub births_by_pay: Vec<[f64; 2]>,
    /// The years births go by pay. 0 for no beginning or no end.
    #[serde(default)]
    pub births_by_pay_years: [i64; 2],
    /// Years over which a town's pay is remembered when people marry.
    #[serde(default)]
    pub births_by_pay_memory: f64,
    pub deaths_per_year: f64,
    /// Added to the death rate in a town with no food at all.
    pub hunger_deaths_per_year: f64,
    /// Share of meals missed up to which nobody dies of it. Beyond it deaths
    /// rise with the logarithm of what is still eaten, as measured in China in
    /// 1960, `hunger_deaths_per_year` being the slope. 0, or left out, has
    /// them rise in step with the meals a town misses.
    #[serde(default)]
    pub hunger_from: f64,
    /// Share of its meals a household takes from its own garden, once it has
    /// eaten what it set by of its own making. No goods or coin change hands.
    #[serde(default)]
    pub garden_share: f64,
    /// Heads in one place who have a garden. In a larger place the rest go
    /// without.
    #[serde(default)]
    pub garden_heads: f64,
    /// Days over which a town's reputation for food is formed.
    pub memory_days: f64,
    /// Days between households weighing up a move.
    pub review_days: u64,
    /// Share of a discontented town that weighs it up each time.
    pub move_share: f64,
    /// People who move together.
    pub group: u32,
    /// Share of meals above which nobody thinks of leaving.
    pub content: f64,
    /// How much better fed another town must be.
    /// Share of a town that, each review, sets out for a well-fed one at least
    /// twice its size. 0 means only hunger moves people.
    #[serde(default)]
    pub town_pull: f64,
    /// Small places lose no larger a share of their hungry than great ones.
    /// Without it at least one group in each hungry place weighs leaving.
    #[serde(default)]
    pub part_groups: bool,
    pub better_by: f64,
    /// Whether people only leave for a larger town where a day's work buys
    /// about as much as at home or more, rather than for its size alone.
    #[serde(default)]
    pub wage_pull: bool,
    /// Town air: above this many heads in the town itself, farmsteads left
    /// out, their deaths a year rise by crowding_deaths for each such number more, up to twice. 0 is no effect.
    #[serde(default)]
    pub crowding_from: u32,
    #[serde(default)]
    pub crowding_deaths: f64,
    /// Years the deaths of crowding begin and end. 0 for the first is from the
    /// start, and for the second without end.
    #[serde(default)]
    pub crowding_years: [i64; 2],
    /// Added to the death rate of those with no roof at all.
    #[serde(default)]
    pub unhoused_deaths: f64,
    /// Days' walk within which households hear of a town.
    pub hear_days: u32,
    pub travel_cost_per_day: f64,
    pub house_size: f64,
    pub house_cost: f64,
    pub empty_house_cost: f64,
    pub house_decay_per_day: f64,
    /// Chance that a group which cannot pay leaves anyway.
    pub destitute_share: f64,
    /// The most a well-off household buys, against a tier's usual goods.
    pub comfort_most: f64,
    /// Coin left over once every good has had its share goes to those still
    /// short only while they cost no more than usual there; the rest is kept.
    #[serde(default)]
    pub dear_goods_wait: bool,
    /// Households lay out on each everyday good the coin its usual amount
    /// usually costs: fewer are bought when it is dear and more when cheap.
    #[serde(default)]
    pub usual_coin: bool,
    /// How many times the cost of the usual goods a budget must be before it
    /// buys more, and how much more again takes it halfway to the most.
    pub comfort_plenty: f64,
    /// How many times the cheapest meal a food of a tier's `diet` may cost
    /// before less of it is eaten.
    #[serde(default = "two")]
    pub diet_dearer: f64,
    /// Growers leave room at their own table for the foods all people like, as
    /// `tier.diet` has them, and keep what they do not eat for the next day.
    #[serde(default)]
    pub growers_eat_alike: bool,
    /// Share of a house's cost that a household with no coin for it can save by
    /// cutting and building themselves.
    #[serde(default)]
    pub own_labour: f64,
    /// Share of the owners' spare coin given each day to those with less than
    /// alms_below coin a head.
    #[serde(default)]
    pub alms: f64,
    #[serde(default)]
    pub alms_below: f64,
    /// Measure the floor in meals of the cheapest food on sale instead: those
    /// with less than this many get alms. 0 goes by `alms_below`.
    #[serde(default)]
    pub alms_meals: f64,
}

/// New settlements.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Founding {
    /// Chance, each time households weigh moving, that a town sends a party.
    pub chance: f64,
    /// How many times likelier a hungry town is to.
    pub hungry_times: f64,
    pub min_town: u32,
    pub party: u32,
    pub range_tiles: f64,
    /// Least distance to any other town.
    pub spacing_tiles: f64,
    /// Food the land must offer, against what the party eats.
    pub food_margin: f64,
    /// Coin each settler needs beyond the journey and the workshops.
    pub coin_per_head: f64,
    pub max_towns: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Tax {
    /// Share of households' spare coin the realm takes each day, for famine
    /// relief.
    pub realm_rate: f64,
    /// Share a town's lord takes each day, on top of rent from the land.
    #[serde(default)]
    pub lord_rate: f64,
    /// The most a town takes each day. It takes only what its public posts
    /// cost, so a poor town may not fill them.
    #[serde(default)]
    pub town_rate: f64,
    /// Coin a head that is never taxed.
    pub free_per_head: f64,
    /// Part of the realm's takings returned to hungry towns. The rest, and
    /// whatever no town needs, goes to the lords.
    pub relief_share: f64,
    /// Share it by the households that go short, so that a fed town's hungry
    /// trade is helped too.
    #[serde(default)]
    pub relief_by_group: bool,
    /// Coin a head a day a town sets aside while it has works still to build.
    #[serde(default)]
    pub works_per_head: f64,
    /// Share of what a trader's load fetches that the town takes.
    #[serde(default)]
    pub duty: f64,
    /// Coin a head a day the realm takes from those who have it, rich or not.
    #[serde(default)]
    pub poll: f64,
}

/// Going where work pays better, trade by trade. What draws is hope: pay there by
/// report, times the chance of a place. What is found is a start among the
/// labourers and servants, or a place that stands open.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Moving {
    /// Share of a place's workers who leave in a year for each unit of the
    /// logarithm of hope there over hope at home. The worst paid go first.
    pub answer: f64,
    /// Share of all who leave the country in a year, by year.
    #[serde(default)]
    pub abroad: Vec<(i64, f64)>,
}

/// Who lives in the villages of a district and who in its town, by trade. Those on
/// the land live out in any case. Who serves, builds or owns is shared between
/// village and town in step with the trades. A place that opened as a town keeps
/// all its crafts within.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Countryside {
    /// Trades carried on in villages, by recipe.
    pub trades: Vec<String>,
    /// Improvements that gather such a trade into mills, whose hands live in town.
    #[serde(default)]
    pub mills: Vec<String>,
}

/// What the realm pays for in its capital, the largest town as the world opens.
/// Shares of all it takes, by year: a straight line from one reading to the next,
/// and level outside them. What is left goes the way it did, for soldiers and
/// sailors among others.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Crown {
    /// Interest on its debt, to those with means in the capital.
    #[serde(default)]
    pub interest: Vec<(i64, f64)>,
    /// The court and the offices of state, to the capital's people.
    #[serde(default)]
    pub offices: Vec<(i64, f64)>,
}

/// Something a town builds once, out of its own purse.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Work {
    pub name: String,
    /// The first year it can be taken on.
    #[serde(default)]
    pub from_year: i64,
    /// Only towns of this many people take it on.
    pub min_people: u32,
    /// Coin in builders' pay for each inhabitant, and materials for each.
    pub coin_per_head: f64,
    #[serde(default)]
    pub materials: BTreeMap<String, f64>,
    /// The fewest days it can be built in.
    pub days: f64,
    /// What it gives: market stalls, harbour berths, and the share it takes off
    /// stores lost and off deaths from disease.
    #[serde(default)]
    pub stalls: u32,
    #[serde(default)]
    pub berths: u32,
    /// How many times as fast ships are loaded and unloaded once it stands, or
    /// the vehicles that need this work, as trains do a station.
    #[serde(default)]
    pub handling: f64,
    #[serde(default)]
    pub stores_lost: f64,
    #[serde(default)]
    pub extra_deaths: f64,
    /// It lays the streets in stone, which the town is then drawn with.
    #[serde(default)]
    pub paves: bool,
    /// Share of ordinary deaths, not just a sickness's, spared once built.
    #[serde(default)]
    pub base_deaths: f64,
    /// Share of the deaths of crowding spared once built, besides that.
    #[serde(default)]
    pub crowding_deaths: f64,
    /// Only a town on water takes it on.
    #[serde(default)]
    pub harbour: bool,
    /// More days of use that its market can sit on without the price falling,
    /// as a place where goods are gathered and passed on.
    #[serde(default)]
    pub stock_days: f64,
    /// Share more room in every store.
    #[serde(default)]
    pub room: f64,
    /// Share more strongly that it draws people looking for a place to live.
    #[serde(default)]
    pub draw: f64,
    /// The picture it is shown with inside the town.
    #[serde(default)]
    pub drawn: Option<String>,
    /// How large that picture is drawn, against the usual.
    #[serde(default)]
    pub drawn_size: Option<f32>,
}

/// The lords and what they crave.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Elite {
    pub lords: usize,
    /// Units each lord wants in a day, by good.
    pub goods: BTreeMap<String, f64>,
    /// Days a fashion lasts, and how much more is wanted of the good in it.
    pub fashion_days: u64,
    pub favourite_times: f64,
    /// Share of a lord's purse paid out daily where they sit.
    pub household_share: f64,
    /// Of that, the share spent at the seat itself. The rest is spread over the
    /// lord's lands.
    #[serde(default)]
    pub at_seat: f64,
    /// Share of a lord's purse they may spend each day on patrols, what a day of
    /// patrols costs for each town on their lands, and how much of the peril to
    /// traders a full set removes.
    #[serde(default)]
    pub patrol_share: f64,
    #[serde(default)]
    pub patrol_cost: f64,
    #[serde(default)]
    pub patrol_cut: f64,
}

/// Striking coin as people multiply.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Mint {
    /// Share of what is wanting that is struck each month.
    pub pace: f64,
    /// Coin keeps pace with what the world makes, where that has grown by more
    /// than its people, so that better tools do not only make prices fall.
    #[serde(default)]
    pub follow_output: bool,
    /// Share of new coin that goes round the households of every town, by
    /// heads. The rest goes to the lords.
    #[serde(default)]
    pub to_households: f64,
}

/// Carrying what the land yields to market.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Haulage {
    /// Share of a hand's output spent carrying a unit of bulk for a day.
    pub haul: f64,
    /// A cart's going on open ground.
    pub km_per_day: f64,
    /// Difficulty per terrain; terrain not listed cannot be crossed.
    pub cost: BTreeMap<Terrain, f64>,
    /// How many tiles from a place its land may lie, each way. 0 is `REACH`.
    #[serde(default)]
    pub reach_tiles: u32,
    /// Woods and mines are as large as the land a town holds, not as the square
    /// about it, which neighbours may share.
    #[serde(default)]
    pub own_deposits: bool,
}

/// How merchants deal from their warehouses.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Dealing {
    /// Towns of this many people have merchants.
    pub from_people: u32,
    /// What they deal in: goods that keep.
    pub goods: Vec<String>,
    /// Coin for each inhabitant that the town puts up to start them.
    pub stake_per_head: f64,
    /// They buy under this share of the usual price, and sell over that one.
    pub buy_below: f64,
    /// Nothing is bought up while the market holds less than this many times
    /// what it aims to. 0 buys whenever the price is low.
    #[serde(default)]
    pub buy_above_target: f64,
    /// Carriers by water and rail may load straight from the warehouses, when
    /// the market stall has grown as dear as the merchants' asking price.
    #[serde(default)]
    pub sell_to_ships: bool,
    pub sell_above: f64,
    /// Days the usual price is reckoned over.
    pub memory_days: f64,
    /// Days of the town's use they will hold, besides what warehouses add.
    pub hold_days: f64,
    /// Days of use bought or sold in a day.
    pub lot_days: f64,
    /// Days of use sent for in one cargo, and how often they look.
    pub cargo_days: f64,
    pub order_days: u64,
    /// Coin to carry a unit of bulk for a day.
    pub freight: f64,
    /// Days between merchants sending home half of what they hold beyond
    /// need.
    #[serde(default = "a_month")]
    pub payout_days: u64,
    /// They sell to their town's market only for the coin it has, and not on
    /// credit as makers and carriers do.
    #[serde(default)]
    pub for_coin: bool,
    /// No merchant gets more for a good from abroad than another would ask who
    /// landed it, or sent for it to a port, and took `sell_above` times what it
    /// cost there.
    #[serde(default)]
    pub undercut: bool,
    /// What they order from abroad is for the towns that buy of them too, by
    /// what those have carried off of late, and not for their own town alone.
    #[serde(default)]
    pub for_inland: bool,
    /// They order from markets abroad too, whenever a good fetches enough more
    /// here than it costs there with the freight, and sell it on for that gain.
    #[serde(default)]
    pub from_abroad: bool,
    /// How many times their own stake they can order abroad for, goods at sea
    /// and debts owed counted, before coin comes home. 0, or left out, is coin in hand only.
    #[serde(default)]
    pub trade_credit: f64,
}

impl Export {
    /// Days of its own use of this good that a town keeps back.
    pub fn keeps(&self, good: &Good) -> f64 {
        if self.reserve_food_only && good.food <= 0.0 { 0.0 } else { self.reserve_days }
    }
}

/// How large towns are fed.
/// Port merchants who gather cargoes inland for the ships.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Export {
    /// Days of its own use a supplier keeps back: only what is above this goes.
    pub reserve_days: f64,
    /// Whether that holds for food alone. Otherwise it holds for every good.
    #[serde(default)]
    pub reserve_food_only: bool,
    /// Days of what the markets over the sea buy that the quays gather, between
    /// them.
    pub cargo_days: f64,
    /// Whether what is piled up on a quay beyond the town's own needs and
    /// stores goes at a price that ships can buy it at, rather than at the
    /// dear price of a rich port.
    #[serde(default)]
    pub quay_prices: bool,
    /// Ports send what they have gathered over the sea on their own account,
    /// pay its freight, and are paid when it lands. Otherwise it waits for a
    /// captain with the coin to buy it.
    #[serde(default)]
    pub consigns: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Provision {
    /// Towns of this many people order ahead.
    pub from_people: u32,
    /// A smaller town orders too where its own fields and waters give less
    /// than this share of the meals it wants. 0 goes by size alone.
    #[serde(default)]
    pub deficit_below: f64,
    /// Days of use a town tries to hold or have coming.
    pub cover_days: f64,
    /// The gap is ordered over this many days.
    pub order_days: f64,
    /// Days of its own use a supplier will not part with.
    pub keep_days: f64,
    /// Coin to carry one unit of bulk for one day.
    pub freight: f64,
    /// Goods bought inland for export. Left out, none are.
    #[serde(default)]
    pub export: Option<Export>,
    /// The foods ordered.
    pub goods: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Seasons {
    /// 0 for no seasons.
    pub year_days: u64,
    /// How long winter is: 1 is even with summer, more lingers in the cold.
    #[serde(default = "one")]
    pub length: f64,
    /// How hard it bites: 1 is a northern winter, 0 none at all.
    #[serde(default = "one")]
    pub depth: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Bandits {
    /// Chance each day that a land trader is robbed in open country.
    pub chance_per_day: f64,
    /// How much of that a fully worn road removes.
    pub road_safety: f64,
    pub coin_taken: f64,
    /// Chance each day that a boat is taken by pirates.
    #[serde(default)]
    pub sea_chance: f64,
}

/// Work and changing trades.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Labour {
    /// Share of a town's people who work.
    pub workforce: f64,
    /// How fast a farm hand's output falls as hands crowd the ground: to this
    /// power of the hands on each tile, over those of the first year. 0 is
    /// not at all.
    #[serde(default)]
    pub land_weight: f64,
    /// Hands crowd only the kind of ground they work: ploughmen the arable,
    /// shepherds the hills. Otherwise all count together, over all dry land.
    #[serde(default)]
    pub crowd_by_ground: bool,
    /// The most of a poorly paid trade that leaves it at one review.
    pub change_share: f64,
    /// Share of a trade's earnings that goes round the whole town.
    pub shared_income: f64,
    /// Owners may enlarge a craft that needs no land up to what all the town's
    /// workers could man, not only to a multiple of its share a head.
    #[serde(default)]
    pub free_craft_scale: bool,
    /// The most of a household's coin left after goods that it spends on
    /// services in a day.
    pub service_budget: f64,
    /// Share of the days that winter leaves farm people without field work which
    /// they give to `cottage` crafts, and are paid for. 0 leaves them idle.
    #[serde(default)]
    pub cottage: f64,
    /// Days a new world is rehearsed, to start each trade near the size it
    /// would settle at. 0 shares people out by what is wanted on paper.
    #[serde(default)]
    pub settle_days: u64,
    /// Hands a usual workshop has room for. A trade with room for more is
    /// several workshops. 0 keeps one workshop to a trade.
    #[serde(default)]
    pub shop_hands: f64,
    /// Most workshops of one trade in a town.
    #[serde(default)]
    pub shop_most: usize,
    /// A workshop splits past this many times a usual size, and is merged
    /// below this share of one.
    #[serde(default = "outgrown")]
    pub shop_outgrown: f64,
    #[serde(default = "dwindled")]
    pub shop_dwindled: f64,
    /// A new trade opens once there is work for this many.
    #[serde(default = "worth_opening")]
    pub shop_worth_opening: f64,
    /// Where nothing pays above the run of things, those earning under this
    /// share of it still look for better. 0 keeps them where they are.
    #[serde(default = "starved")]
    pub starved_share: f64,
    /// Days of inputs a workshop lays by, and of output it can hold back
    /// while the price is poor. 0 keeps no stockroom.
    #[serde(default)]
    pub stockroom_days: f64,
    /// Most a craft, meaning a trade that needs no land, can grow in one change
    /// of trades, as a share of those already in it. 0 puts no limit.
    #[serde(default)]
    pub craft_intake: f64,
    /// Owners draw less of the pay that goes round, the larger their own
    /// share of earnings is.
    #[serde(default)]
    pub owners_share_by_labour: bool,
    /// Those whom services let go take up the free places in the town's
    /// workshops. Off, they spread over all places, taken or not.
    #[serde(default)]
    pub leavers_to_vacancies: bool,
}

fn outgrown() -> f64 {
    1.5
}
fn dwindled() -> f64 {
    0.4
}
fn starved() -> f64 {
    0.25
}
fn worth_opening() -> f64 {
    2.0
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Ownership {
    /// The tier that owns instead of working a trade. Its households are one
    /// group in each town, with their own purse.
    pub owners: String,
    /// The owners' share of what workshops and land earn, after rent.
    pub capital_share: f64,
    /// The lords' share of what is earned from the land.
    pub land_rent: f64,
    /// Tithes and great owners' rents: the share of what a village's land earns
    /// that is spent at its lord's seat, where church and landowners live.
    #[serde(default)]
    pub tithe: f64,
    /// The part of `tithe` that goes to the owners of the place it is raised in,
    /// its parson, squire or abbey, and never sees the lord's seat.
    #[serde(default)]
    pub tithe_at_home: f64,
    /// `tithe` by year, `[[1500, 0.14], [1700, 0.45]]`, in its place: a straight
    /// line from one reading to the next, and level outside them.
    #[serde(default)]
    pub tithe_by_year: Vec<(i64, f64)>,
    /// What part of the coin owners have from the land is spent in the realm's
    /// capital, by the great families who live there for part of the year.
    #[serde(default)]
    pub rent_in_capital: f64,
    /// The tithe of what keeps, grain above all, is taken as sheaves and carted
    /// to the seat to be sold there. Without it the farm sells all, and coin goes.
    #[serde(default)]
    pub tithe_in_kind: bool,
    /// `owners` as a position among the tiers.
    #[serde(skip)]
    pub(crate) tier: usize,
    /// A market short of coin takes no more from households than its owners
    /// can bear.
    #[serde(default)]
    pub losses_from_owners_only: bool,
    /// Days of food an owner keeps when the market's losses are called in: the
    /// rest of the town bears what is beyond that. 0 lets them take it all.
    #[serde(default)]
    pub losses_spare_days: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Investment {
    pub review_days: u64,
    /// Coin an owner keeps, and the share of the rest put in at one review.
    pub reserve_per_head: f64,
    pub most_spent: f64,
    /// What owners have left over after building at home may go into a workshop
    /// in a place they have news of, for a share of what its owners earn.
    #[serde(default)]
    pub elsewhere: bool,
    pub workshops: WorkshopWorks,
    pub stores: StoreWorks,
    pub room: RoomWorks,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkshopWorks {
    /// Added at a time, as a share of the workshop's own size, and the most it
    /// can grow to, in times that size. Land still limits what uses land.
    pub step: f64,
    pub most_times: f64,
    /// Coin for each unit of daily output, in days of that output's usual price.
    pub cost_days: f64,
    /// Not built unless the owners' share would repay it within this.
    pub payback_days: f64,
    /// An upgrade need only repay within that time from all it adds, whoever
    /// gets it, less the lord's rent and tithe. It is still the owners who pay,
    /// and they still begin with what repays themselves soonest.
    #[serde(default)]
    pub full_gain: bool,
    /// Upgrades may be taken in any order, so that one which does not pay
    /// holds up no other.
    #[serde(default)]
    pub any_order: bool,
    /// A workshop with under half its hands may be fitted with what would let it
    /// pay above the run of work, and is judged by what it would make when full.
    #[serde(default)]
    pub refit_empty: bool,
    pub wear_per_day: f64,
    #[serde(default)]
    pub materials: BTreeMap<String, f64>,
    /// `materials` by position among the goods.
    #[serde(skip)]
    pub(crate) material_ids: Vec<(usize, f64)>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StoreWorks {
    /// Enlarged when this full, by this share of the usual room.
    pub full: f64,
    pub step: f64,
    /// Coin for each load of room.
    pub cost: f64,
    pub wear_per_day: f64,
    #[serde(default)]
    pub materials: BTreeMap<String, f64>,
    /// `materials` by position among the goods.
    #[serde(skip)]
    pub(crate) material_ids: Vec<(usize, f64)>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RoomWorks {
    /// A stall or berth is added when this many traders a day are turned away.
    pub turned_a_day: f64,
    pub stall_cost: f64,
    pub berth_cost: f64,
    #[serde(default)]
    pub materials: BTreeMap<String, f64>,
    /// `materials` by position among the goods.
    #[serde(skip)]
    pub(crate) material_ids: Vec<(usize, f64)>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Houses {
    /// Days' work a house needs each day to stay sound.
    pub upkeep: f64,
    /// Days' work to build a house.
    pub build: f64,
    /// Goods used in a day's work.
    pub materials: BTreeMap<String, f64>,
    /// The most of a town's household coin spent on its houses in a day.
    pub budget: f64,
    /// Coin a head left unspent on houses; the tax allowance if not given.
    #[serde(default)]
    pub keep_per_head: Option<f64>,
    /// Share of the houses country people lack that they put up themselves each
    /// month, of wood and clay from the land, without coin. They keep them up
    /// too. 0 leaves all building to those who can pay.
    #[serde(default)]
    pub own_hands: f64,
    /// `materials` by good.
    #[serde(skip)]
    pub(crate) material_ids: Vec<(usize, f64)>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Service {
    pub name: String,
    /// What those who do this work are called.
    pub workers: String,
    /// Times one worker can serve in a day.
    pub per_worker: f64,
    // What calls for the work is one of: `demand`, `per_load`, `houses`, `post` or `dealers`.
    /// What one serving costs, in meals of the cheapest food on sale. Those who
    /// handle loads are paid the toll in place of this.
    #[serde(default)]
    pub fee_meals: f64,
    /// Servings a head wants in a day, by tier.
    #[serde(default)]
    pub demand: BTreeMap<String, f64>,
    /// Share of a day's income that a tier lays out on it, where that buys more
    /// than `demand` asks for.
    #[serde(default)]
    pub of_income: BTreeMap<String, f64>,
    /// Servings called for by each unit of load taken in or out of a town.
    #[serde(default)]
    pub per_load: f64,
    /// Coin a workshop pays for each load carried a kilometre through its town
    /// to market. Above 0, porters' work also grows with the distance across
    /// the town. 0, or left out, counts loads alone and charges nothing.
    #[serde(default)]
    pub street_fee: f64,
    /// Keeping houses up and building new ones. A serving is a day's work.
    #[serde(default)]
    pub houses: Option<Houses>,
    /// A public post, paid from tax.
    #[serde(default)]
    pub post: Option<Post>,
    /// Buying and selling for a living, paid from what trade earns.
    #[serde(default)]
    pub dealers: Option<Dealers>,
    pub color: String,
    /// `demand` in the order of the tiers.
    #[serde(skip)]
    pub(crate) by_tier: Vec<f64>,
    /// `of_income` in the order of the tiers.
    #[serde(skip)]
    pub(crate) income_by_tier: Vec<f64>,
}

/// Shopkeepers and small traders. Without them all that carriers, markets and
/// merchants gain is the owners'.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Dealers {
    /// Their share of those gains; the rest is the owners'.
    pub share: f64,
    /// As many live from it in a town as it can pay this many times what people
    /// there earn on the mean, owners included.
    pub pay: f64,
}

/// A public post: how many a town keeps, and what a full establishment takes
/// off each misfortune, as a share of it.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Post {
    /// Servings a day for each inhabitant.
    pub per_head: f64,
    #[serde(default)]
    pub bandits: f64,
    #[serde(default)]
    pub stores_lost: f64,
    #[serde(default)]
    pub extra_deaths: f64,
}

/// A kind of storage.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Store {
    pub name: String,
    /// Goods kept here. One store names none and takes all the rest.
    #[serde(default)]
    pub goods: Vec<String>,
    /// Load units of room for each inhabitant, and the least a town has.
    pub space_per_head: f64,
    pub least: f64,
    /// Share of the usual spoiling that happens here.
    #[serde(default = "one")]
    pub spoil_factor: f64,
    /// Days of use that makers try to lay by, whatever the price.
    #[serde(default)]
    pub keep_days: f64,
}

impl Store {
    pub fn room(&self, population: u32) -> f64 {
        (self.space_per_head * f64::from(population)).max(self.least)
    }
}

/// Laws, customs and great events that no market brings about.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields, default)]
pub struct Policies {
    /// Days at the start of each year, in spring, when no meat is eaten.
    pub lent_days: u64,
    /// Guilds: a craft that makes no food is barred below this many heads.
    pub bannmeile_people: u32,
    /// Those on a lord's land leave only when destitute.
    pub serfdom: bool,
    /// The most food sells for, in times its usual price. 0 for no ceiling.
    pub food_price_cap: f64,
    /// Markets over the sea with which there is no trade.
    pub embargoed: Vec<String>,
    /// Years, first and last, of a great war: wars and camp sickness come four
    /// times as often and are far harsher.
    pub great_war: Option<[i64; 2]>,
    /// Law and custom that keep people where they are, each for its time. Of
    /// those in force at once, the strictest counts.
    pub bonds: Vec<Bond>,
    /// From this many heads a place is a town: its own people are free, and
    /// newcomers need its leave.
    #[serde(default = "town_heads")]
    pub free_from_people: u32,
}

fn town_heads() -> u32 {
    100
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Bond {
    pub name: String,
    pub from_year: i64,
    /// The first year it no longer holds. 0 for never.
    #[serde(default)]
    pub until_year: i64,
    /// Share of villagers tied to the land they work, who leave it only when
    /// destitute, as runaways.
    #[serde(default)]
    pub bound: f64,
    /// Share of those who would settle in a town that are turned away, as
    /// having no trade, kin or coin to be let in on.
    #[serde(default)]
    pub turned_away: f64,
}

/// A sudden misfortune around one town.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub name: String,
    /// How often one happens somewhere, on average.
    pub per_year: f64,
    /// None breaks out before this year; 0: from the first.
    #[serde(default)]
    pub from_year: i64,
    /// Nor once this year begins; 0: for good.
    #[serde(default)]
    pub until_year: i64,
    pub days: u64,
    pub radius_tiles: f64,
    /// Output of these goods is multiplied while it lasts.
    #[serde(default)]
    pub output: BTreeMap<String, f64>,
    #[serde(default)]
    pub extra_deaths: f64,
    /// Share of a town's chest seized each day for the army, to its lord.
    #[serde(default)]
    pub treasury_levy: f64,
    /// Roads and seas near it are this many times as dangerous.
    #[serde(default)]
    pub peril_times: f64,
    /// Its dead are mostly men of fighting age, and men are called to it.
    #[serde(default)]
    pub male_deaths: bool,
    /// Share of stored goods destroyed at once.
    #[serde(default)]
    pub stores_lost: f64,
    /// Strikes only towns with this ground within reach, such as a river.
    #[serde(default)]
    pub near: Option<Terrain>,
    /// Share of hands called away while it lasts, as for war.
    #[serde(default)]
    pub muster: f64,
    /// Share of spare coin a town's lord takes each day besides, while it lasts.
    #[serde(default)]
    pub levy: f64,
    /// Share of the people killed at once, and of the houses destroyed.
    #[serde(default)]
    pub killed: f64,
    #[serde(default)]
    pub houses_lost: f64,
    /// Chance that a trader arriving from a stricken town brings it along.
    #[serde(default)]
    pub spreads: f64,
    /// Bulk of goods arriving that brings it with that chance: more brings it
    /// more often, in however many carts it comes. 0, or left out, counts each
    /// vehicle alike, full or empty.
    #[serde(default)]
    pub spread_load: f64,
    /// No physician, well or other care keeps it out or makes it milder.
    #[serde(default)]
    pub past_care: bool,
    /// A place in reach of several outbreaks at once dies of one, not of each.
    #[serde(default)]
    pub caught_once: bool,
    /// It comes in waves over the whole country. Each begins in the largest
    /// town, and every other place draws once whether it is struck:
    /// [real people in the place itself, chance, chance with a harbour], from
    /// the smallest size up. Empty: it starts anywhere, and goes by `spreads`.
    #[serde(default)]
    pub waves: Vec<[f64; 3]>,
    /// A wave lasts so long. The places it strikes fall sick on days spread
    /// evenly over it.
    #[serde(default)]
    pub wave_days: u64,
}

impl Event {
    pub fn known_in(&self, year: i64) -> bool {
        within(self.from_year, self.until_year, year)
    }
}

/// How a market deals when it has not the coin to pay.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Unpaid {
    /// It takes everything and runs into debt, which is coin made from nothing.
    #[default]
    Credit,
    /// It takes what it can pay for. The rest waits in the maker's stockroom.
    Wait,
    /// It takes the goods on consignment and owes the maker until coin comes in.
    Consign,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    pub price_elasticity: f64,
    pub toll: f64,
    /// Bulk a day that is loaded or unloaded for one vehicle at a market
    /// stall, and for one ship at a berth. A larger load keeps it there, taking
    /// up its place, for further days. Zero: all is done in no time.
    #[serde(default)]
    pub stall_bulk_per_day: f64,
    #[serde(default)]
    pub berth_bulk_per_day: f64,
    /// The dealer's margin: the gap between what a market asks and pays, as a
    /// share of the going price.
    pub margin: f64,
    /// Days over which a town's demand follows what it eats.
    pub demand_days: f64,
    /// Share of meals every food is stocked for, eaten or not.
    pub novelty_share: f64,
    pub instant_news: bool,
    // What the rest mean is told in the packs.
    pub stock_days: f64,
    /// But no more than this many times the days a good takes to spoil.
    pub shelf_lives: f64,
    /// A workshop keeps cash for the inputs of this many times what it last
    /// made, and never for more than its room.
    pub reserve_output: f64,
    pub min_stock: f64,
    pub scarcity_min: f64,
    pub scarcity_max: f64,
    pub glut_from: f64,
    pub glut_full: f64,
    pub worthless_price: f64,
    pub makers_price: f64,
    pub reserve_price: f64,
    pub work_floor: f64,
    /// Drop `work_floor` for work that buys inputs: such a shop already stops
    /// when what it makes no longer pays for them, so its price can fall as
    /// inputs cheapen and hands make more.
    #[serde(default)]
    pub crafts_stop_on_cost: bool,
    /// A workshop weighs what it is paid for its goods, after the market's cut
    /// and what the market owes, against what it pays for inputs. Off, it goes
    /// by the middle price of both.
    #[serde(default)]
    pub true_craft_margin: bool,
    /// The owners put up the coin a newly opened workshop needs to buy its
    /// first inputs. Needs `[ownership]`.
    #[serde(default)]
    pub stake_new_shops: bool,
    pub work_margin: f64,
    pub coin_factor_min: f64,
    pub coin_factor_max: f64,
    pub market_coin_per_head: f64,
    /// Coin each inhabitant's household has when the world begins.
    #[serde(default = "household_coin")]
    pub household_coin_per_head: f64,
    /// Coin a workshop keeps by, besides what its inputs cost.
    #[serde(default = "workshop_cash")]
    pub workshop_cash: f64,
    pub people_per_stall: u32,
    pub people_per_berth: u32,
    pub min_stalls: u32,
    pub min_berths: u32,
    /// Whether a growing town lays out stalls and berths of its own. If not,
    /// all beyond the least is built by owners who have seen traders turned
    /// away.
    #[serde(default = "yes")]
    pub room_grows: bool,
    /// Food orders and merchants pay freight by the vehicle that does the run,
    /// not one rate by land and water alike.
    #[serde(default)]
    pub freight_by_vehicle: bool,
    /// How many times its float a market may owe. The deeper in debt it is,
    /// the less it pays for what it is offered, down to nothing at this limit.
    /// Left out, it pays in full however much it owes.
    #[serde(default)]
    pub credit_floats: Option<f64>,
    /// What a market does with a workshop's goods when it lacks the coin.
    #[serde(default)]
    pub unpaid: Unpaid,
    /// A market keeps coin up to this many times its float before its gains go
    /// to the town.
    #[serde(default = "one")]
    pub keep_floats: f64,
    /// Share of the gains above that paid out each day.
    #[serde(default = "a_fifth")]
    pub sweep: f64,
    /// Share of a workshop's spare coin paid out each day. Under 1 it holds a
    /// cushion, and pays on days when nothing was sold.
    #[serde(default = "one")]
    pub wage_sweep: f64,
    /// Share of the food they make that its makers may take for their own
    /// table, up to what they eat, without selling it and buying it back. 0, or
    /// left out, sends all of it through the market.
    #[serde(default)]
    pub own_food: f64,
    /// Share of what the markets over the sea want each day that harbour towns
    /// count as their own use, between them. The price on the quay then draws
    /// goods there for the ships. 0, or left out, counts local use alone.
    #[serde(default)]
    pub export_demand: f64,

    // Changes proposed in docs/archive/clamping_audit.md, each off unless a pack or a
    // trial turns it on, to be measured before any becomes usual.
    /// A town's price level counts at least this many model people.
    #[serde(default = "twenty")]
    pub least_people_priced: u32,
    /// A coin-poor town lets traders have its own surplus below the usual
    /// lowest price, in step with its price level.
    #[serde(default)]
    pub poor_sell_cheaper: bool,
    /// What is asked over the sea is heard every day, not only at the start.
    #[serde(default)]
    pub outside_news_daily: bool,
    /// A trader going to fetch a load takes what pays its own handling there.
    #[serde(default)]
    pub fetch_backhaul: bool,
    /// Traders reckon with the days that loading and unloading will take, and
    /// what those cost.
    #[serde(default)]
    pub count_laytime: bool,
    /// Food ordered ahead and merchants' cargoes travel as traders' loads do:
    /// they wear the roads, may be robbed and may carry sickness, and buyers
    /// allow for what is lost.
    #[serde(default)]
    pub cargoes_travel: bool,
    /// Days that ordered food and merchants' cargoes wait for a trader with
    /// room to carry them for pay. After that, or always at 0, the supplier's
    /// people take them.
    #[serde(default)]
    pub freight_waits: u64,
    /// A boat takes further goods for the same port, filling its hold until
    /// none pays.
    #[serde(default)]
    pub mixed_cargo: bool,
    /// Coin short of the whole basket of everyday goods is split across it, so
    /// that none goes without because others were bought before it.
    #[serde(default)]
    pub share_goods_budget: bool,
    /// A town short of a workshop's usual input also aims to stock what can
    /// stand in for it.
    #[serde(default)]
    pub demand_substitutes: bool,
    /// Where a good is made that nobody there uses, its price may rise to what
    /// it fetches over the sea, less the merchant's share and the carriage to
    /// the port, and the market holds a month of its making for the merchants.
    /// Without it, such a price stops at `makers_price`.
    #[serde(default)]
    pub makers_sell_abroad: bool,
    /// A market abroad sells only what it has cheaper than here, those goods
    /// with a price under 1 in the pack. What it came to buy it gets from us
    /// alone, uses up at its `daily`, and pays the pack's price for, never
    /// more. Otherwise it sells back whatever it holds, and fills its own
    /// stock if we do not.
    #[serde(default)]
    pub abroad_sells_its_own: bool,
    /// The markets abroad settle with one another every day, so that what one
    /// gains by us can pay for what another buys. Otherwise each has a purse
    /// of its own.
    #[serde(default)]
    pub abroad_settles_together: bool,
    /// What trade with markets that settle brings in over what it takes out is
    /// lent abroad the same day by those who own, and what it falls short by
    /// comes to them as what shipping and lending earn there. So no coin
    /// piles up in the country, nor runs out of it.
    #[serde(default)]
    pub surplus_lent: bool,
    /// What traders take out of a town counts as demand there, averaged over
    /// this many days. 0 leaves it out.
    #[serde(default)]
    pub offtake_days: f64,
    /// With demand_as_worked: a market still aims to supply the hands there
    /// are for a workshop, though it stood idle yesterday.
    #[serde(default)]
    pub stock_for_hands: bool,
    /// Workshops are stocked for what they have lately made, not for what they
    /// could make.
    #[serde(default)]
    pub demand_as_worked: bool,
    /// A market stocks food for the meals bought there, and not for those
    /// growers eat of their own (`own_food`).
    #[serde(default)]
    pub stock_for_buyers: bool,
    /// The stock a store lays by for winter changes hands at the usual price.
    #[serde(default)]
    pub hold_winter_store: bool,
    /// How far that store weighs on the price, from 0 (not at all) to 1 (as
    /// much as any other stock).
    #[serde(default)]
    pub store_weighs: f64,
    /// Consigned debts shrink as the maker's own good spoils, not as the whole
    /// town's stock does.
    #[serde(default)]
    pub consign_spoils_own: bool,
    /// Trips cost and earn by their true length, not by whole days.
    #[serde(default)]
    pub sub_day_routes: bool,
}

impl Config {
    /// Sets the map, and a history of misfortune of its own for it, for programs
    /// that compare many. Luck from small seeds is no good: `Rng::keyed` mixes the
    /// day into the seed bit by bit, so map 2 would have map 1's plagues within
    /// two weeks of the same date.
    pub fn on_map(&mut self, map: u64, history: u64) {
        self.seed = map;
        let mixed = crate::rng::Rng::new(map).next_u64();
        self.luck_seed = Some(crate::rng::Rng::new(mixed ^ history).next_u64());
    }

    pub fn parse(text: &str) -> Result<Config, String> {
        Config::finish(toml::from_str(text).map_err(|e| e.to_string())?)
    }

    /// A pack with a region laid over it: the region says only what differs.
    pub fn parse_region(text: &str, region: &str) -> Result<Config, String> {
        Config::parse_layers(text, &[region])
    }

    /// A pack with several files laid over it in turn, each saying only what
    /// differs, as a region and then a setting under test.
    pub fn parse_layers(text: &str, layers: &[&str]) -> Result<Config, String> {
        let mut base: toml::Value = toml::from_str(text).map_err(|e| e.to_string())?;
        for layer in layers {
            let mut region: toml::Value = toml::from_str(layer).map_err(|e| e.to_string())?;
            // Things the region calls by another name are renamed first, so that
            // it speaks of them by its own.
            if let Some(toml::Value::Table(names)) = region.as_table_mut().and_then(|t| t.remove("rename")) {
                // One that is not a name would do nothing, and nobody would know.
                if let Some((old, _)) = names.iter().find(|(_, new)| !new.is_str()) {
                    return Err(format!("rename: {old} must be given a name, as in {old} = \"another\""));
                }
                rename(&mut base, &names);
            }
            overlay(&mut base, region);
        }
        Config::finish(base.try_into().map_err(|e: toml::de::Error| e.to_string())?)
    }

    fn finish(mut c: Config) -> Result<Config, String> {
        c.check()?;
        if c.policies.bonds.iter().any(|b| !(0.0..=1.0).contains(&b.bound) || !(0.0..=1.0).contains(&b.turned_away)) {
            return Err("policies.bonds: bound and turned_away must be from 0 to 1".into());
        }
        if c.mint.as_ref().is_some_and(|m| !(0.0..=1.0).contains(&m.pace) || !(0.0..=1.0).contains(&m.to_households)) {
            return Err("mint: pace and to_households must be from 0 to 1".into());
        }
        if let Some(h) = &c.haulage {
            if !(h.haul >= 0.0 && h.km_per_day > 0.0 && h.cost.values().all(|&x| x > 0.0)) {
                return Err("haulage: haul must not be negative, km_per_day and costs above 0".into());
            }
        }
        if let Some(m) = &c.merchants {
            if !(m.buy_below > 0.0 && m.sell_above >= m.buy_below && m.memory_days >= 1.0 && m.order_days >= 1 && m.stake_per_head >= 0.0) {
                return Err("merchants: buy_below, sell_above, memory_days, order_days and stake_per_head must be sensible".into());
            }
            if let Some(g) = m.goods.iter().find(|g| c.good_index(g).is_none()) {
                return Err(format!("merchants: no good called '{g}'"));
            }
        }
        if let Some(p) = &c.provision {
            if p.order_days < 1.0 || p.cover_days <= 0.0 || p.keep_days < 0.0 || p.freight < 0.0 {
                return Err("provision: order_days from 1, cover_days above 0, keep_days and freight from 0".into());
            }
            if let Some(g) = p.goods.iter().find(|g| c.good_index(g).is_none()) {
                return Err(format!("provision: unknown good '{g}'"));
            }
        }
        c.resolve();
        Ok(c)
    }

    /// Turns names into positions, so that each day need not search for them.
    /// The names have been checked.
    pub(crate) fn resolve(&mut self) {
        let goods: Vec<String> = self.goods.iter().map(|g| g.name.clone()).collect();
        let index = |name: &String| goods.iter().position(|g| g == name).unwrap_or(0);
        let by_good = |map: &BTreeMap<String, f64>| map.iter().map(|(name, &n)| (index(name), n)).collect();
        let catch_all = self.stores.iter().position(|k| k.goods.is_empty()).unwrap_or(0);
        for good in &mut self.goods {
            good.store = self.stores.iter().position(|k| k.goods.contains(&good.name)).unwrap_or(catch_all);
        }
        for r in &mut self.recipes {
            r.output_id = index(&r.output);
            r.input_ids = by_good(&r.inputs);
            r.byproduct_ids = by_good(&r.byproducts);
            r.substitute_ids = r.inputs.keys().map(|k| r.substitutes.get(k).map(|(with, n)| (index(with), *n))).collect();
            for u in &mut r.upgrades {
                u.material_ids = by_good(&u.materials);
            }
            if let Some(kit) = &mut r.kit {
                kit.good_id = index(&kit.good);
            }
        }
        if let Some(o) = &mut self.ownership {
            o.tier = self.tiers.iter().position(|t| t.name == o.owners).unwrap_or(0);
        }
        for service in &mut self.services {
            service.by_tier = self.tiers.iter().map(|t| service.demand.get(&t.name).copied().unwrap_or(0.0)).collect();
            service.income_by_tier = self.tiers.iter().map(|t| service.of_income.get(&t.name).copied().unwrap_or(0.0)).collect();
            if let Some(houses) = &mut service.houses {
                houses.material_ids = by_good(&houses.materials);
            }
        }
        if let Some(v) = &mut self.investment {
            v.workshops.material_ids = by_good(&v.workshops.materials);
            v.stores.material_ids = by_good(&v.stores.materials);
            v.room.material_ids = by_good(&v.room.materials);
        }
        for tier in &mut self.tiers {
            tier.good_ids = by_good(&tier.goods);
            tier.swap_ids = tier.goods.keys().map(|k| tier.instead.get(k).map(&index)).collect();
            tier.diet_ids = by_good(&tier.diet);
        }
        for t in 0..self.tiers.len() {
            self.share_spending(t);
        }
        for market in &mut self.outside {
            for offer in market.goods.values_mut() {
                offer.wars = market.wars.iter().map(|&(from, to, buys, sells)| (from, to, if offer.price >= 1.0 { buys } else { sells })).collect();
            }
        }
    }

    /// The amounts tiers want in this year, where the pack dates them.
    pub(crate) fn date_wants(&mut self, year: i64) {
        for t in 0..self.tiers.len() {
            let tier = &mut self.tiers[t];
            if tier.goods_by_year.is_empty() {
                continue;
            }
            for (k, name) in tier.goods.keys().enumerate() {
                if let Some(amount) = tier.goods_by_year.get(name).and_then(|dated| by_line(dated, year)) {
                    tier.good_ids[k].1 = amount;
                }
            }
            self.share_spending(t);
        }
    }

    /// Shares a tier's coin out by its `spend`, for the amounts it wants now.
    fn share_spending(&mut self, t: usize) {
        let prices: BTreeMap<String, f64> = self.goods.iter().map(|g| (g.name.clone(), g.base_price)).collect();
        let tier = &mut self.tiers[t];
        let amounts: BTreeMap<String, f64> = tier.goods.keys().cloned().zip(tier.good_ids.iter().map(|x| x.1)).collect();
        let all: f64 = tier.spend.values().sum();
        // A good that a region or trial adds, and `spend` does not name, weighs
        // in by its cost, as those that are named do on the whole.
        let cost = |k: &String| amounts.get(k).copied().unwrap_or(0.0) * prices.get(k).copied().unwrap_or(0.0);
        let named: f64 = tier.goods.keys().filter(|k| tier.spend.contains_key(*k)).map(cost).sum();
        let weight: f64 = tier.goods.keys().filter_map(|k| tier.spend.get(k)).sum();
        let extra = |k: &String| if tier.spend.is_empty() || tier.spend.contains_key(k) || named <= 0.0 { 0.0 } else { cost(k) * weight / named };
        let all = all + tier.goods.keys().map(extra).sum::<f64>();
        let part = |k: &str| tier.spend.get(k).copied().unwrap_or_else(|| extra(&k.to_string())) / all.max(1e-9);
        tier.spend_goods = tier.goods.keys().map(|k| part(k)).collect();
        tier.spend_services = (!tier.spend.is_empty()).then(|| part("services"));
    }

    pub fn good_index(&self, name: &str) -> Option<usize> {
        self.goods.iter().position(|g| g.name == name)
    }

    fn check(&self) -> Result<(), String> {
        if self.recipes.iter().any(|r| !(r.regrow >= 0.0 && r.regrow.is_finite())) {
            return Err("a recipe's regrow must not be negative".into());
        }
        if self.transports.iter().any(|t| !(t.downstream > 0.0 && t.upstream > 0.0)) {
            return Err("a transport's downstream and upstream must be above 0".into());
        }
        if !(self.market.wage_sweep > 0.0 && self.market.wage_sweep <= 1.0) {
            return Err("market: wage_sweep must be above 0 and at most 1".into());
        }
        if !(self.policies.food_price_cap >= 0.0 && self.policies.lent_days <= 365) {
            return Err("policies: food_price_cap must not be negative, lent_days at most 365".into());
        }
        let m = &self.map;
        if m.width < 30 || m.height < 20 || m.km_per_tile <= 0.0 {
            return Err("map: at least 30 by 20 tiles, with a positive size".into());
        }
        if !m.ranks.is_empty() {
            if m.ranks.iter().map(|r| r.count).sum::<usize>() != m.settlements {
                return Err("map: the ranks' counts must add to settlements".into());
            }
            if m.ranks.iter().any(|r| r.population[0] == 0 || r.population[0] > r.population[1]) {
                return Err("map: each rank needs a valid population range".into());
            }
        }
        if m.settlements < 2 || m.population[0] == 0 || m.population[0] > m.population[1] {
            return Err("map: need two or more settlements and a valid population range".into());
        }
        if let Some(g) = self.goods.iter().find(|g| g.measure.as_ref().is_some_and(|m| m.kg <= 0.0)) {
            return Err(format!("good '{}': its measure needs a weight", g.name));
        }
        for t in &self.transports {
            if t.capacity <= 0.0 || t.km_per_day <= 0.0 || t.cost.values().any(|&c| c <= 0.0) {
                return Err(format!("{}: capacity, speed and terrain costs must be positive", t.name));
            }
            if t.price < 0.0 || t.share < 0.0 {
                return Err(format!("{}: price and share cannot be negative", t.name));
            }
        }
        // Everyone must be able to fall back on something that needs no water.
        if !self.transports.first().is_some_and(|t| !t.quay && t.price == 0.0) {
            return Err("the first transport must be a free one that travels by land".into());
        }
        if let Some(t) = self.transports.iter().find(|t| t.share > 0.0 && t.from_year > self.scenery.year) {
            return Err(format!("{}: no trader can start with what is not yet known", t.name));
        }
        let shares: f64 = self.transports.iter().map(|t| t.share).sum();
        if (shares - 1.0).abs() > 1e-6 {
            return Err(format!("transport shares add to {shares}, not 1"));
        }
        if !(0.0..=1.0).contains(&self.traders.wander) {
            return Err("traders: wander must be from 0 to 1".into());
        }
        if self.traders.markets_known < 2 {
            return Err("traders: markets_known must be at least 2".into());
        }
        let known = |name: &String| self.recipes.iter().flat_map(|r| &r.upgrades).any(|u| u.name == *name && u.from_year <= self.scenery.year);
        if let Some(name) = self.map.opens_with.iter().find(|n| !known(n)) {
            return Err(format!("map: opens_with has \"{name}\", which is no improvement known by the year the world begins"));
        }
        let p = &self.people;
        let rates = [
            p.births_per_year,
            p.deaths_per_year,
            p.hunger_deaths_per_year,
            p.travel_cost_per_day,
            p.house_cost,
            p.empty_house_cost,
        ];
        if rates.iter().any(|&x| !(x >= 0.0 && x.is_finite())) {
            return Err("people: rates and costs cannot be negative".into());
        }
        let by_pay = &p.births_by_pay;
        if by_pay.iter().flatten().any(|&x| !(x >= 0.0 && x.is_finite())) || by_pay.windows(2).any(|w| w[0][0] >= w[1][0]) {
            return Err("people: births_by_pay must rise in pay, with no rate below 0".into());
        }
        if !by_pay.is_empty() && !(p.births_by_pay_memory > 0.0) {
            return Err("people: births_by_pay needs births_by_pay_memory above 0".into());
        }
        let shares = [p.move_share, p.content, p.destitute_share, p.house_decay_per_day];
        if shares.iter().any(|x| !(0.0..=1.0).contains(x)) {
            return Err("people: shares must lie between 0 and 1".into());
        }
        if p.review_days == 0 || p.group == 0 || p.hear_days == 0 {
            return Err("people: review_days, group and hear_days must be positive".into());
        }
        if !(p.memory_days >= 1.0 && p.house_size >= 1.0) {
            return Err("people: memory_days and house_size must be at least 1".into());
        }
        let f = &self.founding;
        if !((0.0..=1.0).contains(&f.chance) && f.hungry_times >= 0.0) {
            return Err("founding: chance must lie between 0 and 1".into());
        }
        if f.party == 0 || f.min_town < f.party {
            return Err("founding: party must be positive and no larger than min_town".into());
        }
        if !(f.range_tiles > 0.0 && f.spacing_tiles >= 1.0 && f.food_margin >= 0.0 && f.coin_per_head >= 0.0) {
            return Err("founding: distances and margins must be positive".into());
        }
        let share = |x: f64| (0.0..=1.0).contains(&x);
        let t = &self.tax;
        if ![t.realm_rate, t.lord_rate, t.town_rate, t.relief_share].into_iter().all(share) || !(t.free_per_head >= 0.0) {
            return Err("tax: rates must lie between 0 and 1".into());
        }
        if t.realm_rate + t.lord_rate + t.town_rate > 1.0 {
            return Err("tax: the three rates come to more than the whole".into());
        }
        for w in &self.works {
            if !(w.coin_per_head > 0.0 && w.days >= 1.0 && share(w.stores_lost) && share(w.extra_deaths) && share(w.base_deaths)) {
                return Err(format!("work {}: needs a cost, days, and cuts from 0 to 1", w.name));
            }
            if let Some(name) = w.materials.keys().find(|n| self.good_index(n).is_none()) {
                return Err(format!("work {}: unknown good '{name}'", w.name));
            }
        }
        if !(share(self.tax.duty) && self.tax.poll >= 0.0 && self.tax.works_per_head >= 0.0) {
            return Err("tax: duty must lie between 0 and 1, and poll and works_per_head be no less than 0".into());
        }
        let known = |name: &String| self.good_index(name).is_some();
        for r in &self.recipes {
            if !r.byproducts.keys().all(known) || !r.substitutes.iter().all(|(k, (with, n))| r.inputs.contains_key(k) && known(with) && *n > 0.0) {
                return Err(format!("recipe {}: by-products and substitutes must name goods, and substitutes an input", r.name));
            }
        }
        for t in &self.tiers {
            if !t.instead.iter().all(|(a, b)| t.goods.contains_key(a) && known(b)) {
                return Err(format!("tier {}: instead must name a wanted good and another good", t.name));
            }
        }
        if let Some(t) = self.transports.iter().find(|t| t.needs.as_ref().is_some_and(|n| !self.works.iter().any(|w| &w.name == n))) {
            return Err(format!("transport {}: needs a work that is not in the pack", t.name));
        }
        let share = |x: f64| (0.0..=1.0).contains(&x);
        let amount = |x: f64| x >= 0.0 && x.is_finite();
        let p = &self.people;
        if !(share(p.own_labour) && share(p.alms) && amount(p.alms_below) && share(p.town_pull)) {
            return Err("people: own_labour and alms must lie between 0 and 1, alms_below be no less than 0".into());
        }
        let e = &self.elite;
        if !(share(e.patrol_share) && share(e.patrol_cut) && amount(e.patrol_cost)) {
            return Err("elite: patrol_share and patrol_cut must lie between 0 and 1, patrol_cost be no less than 0".into());
        }
        if !share(self.bandits.sea_chance) {
            return Err("bandits: sea_chance must lie between 0 and 1".into());
        }
        if let Some(v) = self.events.iter().find(|v| !(share(v.muster) && share(v.levy))) {
            return Err(format!("event '{}': muster and levy must lie between 0 and 1", v.name));
        }
        if !amount(self.traders.sell_floor) {
            return Err("traders: sell_floor cannot be negative".into());
        }
        if let Some(r) = self.recipes.iter().find(|r| !(amount(r.deposit) && r.byproducts.values().all(|&n| n > 0.0 && n.is_finite()))) {
            return Err(format!("recipe {}: deposit cannot be negative, and by-products must be positive", r.name));
        }
        if let Some(w) = self.works.iter().find(|w| !w.materials.values().all(|&n| n > 0.0 && n.is_finite())) {
            return Err(format!("work {}: materials must be positive", w.name));
        }
        let l = &self.labour;
        if ![l.shop_hands, l.stockroom_days, l.craft_intake, l.shop_outgrown, l.shop_dwindled, l.shop_worth_opening, l.starved_share].into_iter().all(amount) {
            return Err("labour: workshop and stockroom numbers cannot be negative".into());
        }
        for o in &self.outside {
            if !(o.credit >= 0.0 && o.credit.is_finite() && o.days_away <= 1000) {
                return Err(format!("outside {}: credit and days_away cannot be negative", o.name));
            }
            if !(o.elastic_supply >= 0.0 && o.elastic_supply.is_finite() && o.coin_most >= 1.0 && o.coin_most.is_finite()) {
                return Err(format!("outside {}: elastic_supply cannot be negative, nor coin_most under 1", o.name));
            }
            if o.wars.iter().any(|&(from, to, buys, sells)| to < from || ![buys, sells].iter().all(|x| *x > 0.0 && x.is_finite())) {
                return Err(format!("outside {}: a war is its first and last year, and what is then bought and sold, above 0", o.name));
            }
            if o.foreign_ships.windows(2).any(|x| x[0].0 >= x[1].0) || o.foreign_ships.iter().any(|x| !(0.0..=1.0).contains(&x.1)) {
                return Err(format!("outside {}: foreign_ships must be shares from 0 to 1 in order of years", o.name));
            }
            for (name, offer) in &o.goods {
                if self.good_index(name).is_none() || !(offer.price > 0.0 && offer.price.is_finite() && offer.daily > 0.0 && offer.daily.is_finite()) {
                    return Err(format!("outside {}: {name} needs to be a good, with a price and daily above 0", o.name));
                }
                for (what, dated) in [("daily_by_year", &offer.daily_by_year), ("price_by_year", &offer.price_by_year)] {
                    if dated.iter().any(|x| !(x.1 > 0.0 && x.1.is_finite())) || dated.windows(2).any(|x| x[0].0 >= x[1].0) {
                        return Err(format!("outside {}: {name}: {what} needs its years in order and figures above 0", o.name));
                    }
                }
            }
        }
        if e.fashion_days == 0 || !share(e.household_share) || !share(e.at_seat) || e.favourite_times < 0.0 {
            return Err("elite: fashion_days must be positive and shares between 0 and 1".into());
        }
        let known = |name: &String| self.goods.iter().any(|g| &g.name == name);
        if let Some(name) = e.goods.keys().find(|&n| !known(n)) {
            return Err(format!("elite: unknown good '{name}'"));
        }
        let b = &self.bandits;
        if !(share(b.chance_per_day) && share(b.road_safety) && share(b.coin_taken)) {
            return Err("bandits: shares must lie between 0 and 1".into());
        }
        if !share(self.market.store_weighs) {
            return Err("market: store_weighs must lie between 0 and 1".into());
        }
        if let Some(r) = self.recipes.iter().find(|r| !share(r.winter)) {
            return Err(format!("recipe '{}': winter must lie between 0 and 1", r.name));
        }
        for v in &self.events {
            if let Some(name) = v.output.keys().find(|&n| !known(n)) {
                return Err(format!("event '{}': unknown good '{name}'", v.name));
            }
            if !(v.per_year >= 0.0 && v.spread_load >= 0.0 && share(v.stores_lost) && v.extra_deaths >= 0.0 && v.output.values().all(|&x| x >= 0.0) && share(v.killed) && share(v.houses_lost) && share(v.spreads)) {
                return Err(format!("event '{}': numbers cannot be negative", v.name));
            }
        }
        if let Some(v) = self.events.iter().find(|v| !v.waves.iter().all(|w| w[0] >= 0.0 && share(w[1]) && share(w[2])) || !v.waves.is_sorted_by(|a, b| a[0] < b[0]) || (!v.waves.is_empty() && v.spreads > 0.0)) {
            return Err(format!("event '{}': waves go by rising size with chances from 0 to 1, and not together with spreads", v.name));
        }
        let above = |x: f64| x > 0.0 && x.is_finite();
        let least = |x: f64| x >= 0.0 && x.is_finite();
        if self.events.iter().any(|v| !(share(v.treasury_levy) && share(v.levy) && share(v.muster) && least(v.peril_times))) {
            return Err("event: treasury_levy, levy and muster must be from 0 to 1, and peril_times not negative".into());
        }
        if self.scale.as_ref().is_some_and(|x| !(above(x.people_per_head) && above(x.bulk_kg) && x.pence_per_coin.is_none_or(above))) {
            return Err("scale: people_per_head, bulk_kg and pence_per_coin must be positive".into());
        }
        if self.traders.grow.as_ref().is_some_and(|g| !(g.review_days > 0 && g.judged_days > 0 && above(g.payback_days) && least(g.living_meals))) {
            return Err("traders.grow: days must be positive and living_meals not negative".into());
        }
        if self.merchants.as_ref().is_some_and(|m| !(m.payout_days > 0 && above(m.lot_days) && least(m.hold_days) && above(m.cargo_days) && least(m.freight) && least(m.buy_above_target) && least(m.trade_credit))) {
            return Err("merchants: payout_days, lot_days and cargo_days must be positive, and nothing negative".into());
        }
        if self.transports.iter().any(|t| !share(t.at_rest)) {
            return Err("transport: at_rest must be from 0 to 1".into());
        }
        let d = &self.market;
        if !(d.credit_floats.is_none_or(above) && share(d.sweep) && share(d.own_food) && least(d.keep_floats) && d.least_people_priced >= 1) {
            return Err("market: credit_floats and least_people_priced must be positive, sweep and own_food from 0 to 1, keep_floats not negative".into());
        }
        if let Some(b) = self.policies.bonds.iter().find(|b| b.until_year != 0 && b.until_year <= b.from_year) {
            return Err(format!("policies.bonds: '{}' ends before it begins", b.name));
        }
        if self.stores.iter().filter(|k| k.goods.is_empty()).count() != 1 {
            return Err("store: exactly one must name no goods, to take the rest".into());
        }
        for k in &self.stores {
            if let Some(name) = k.goods.iter().find(|&n| !known(n)) {
                return Err(format!("store '{}': unknown good '{name}'", k.name));
            }
            if !(k.space_per_head >= 0.0 && k.least >= 0.0 && k.spoil_factor >= 0.0 && k.keep_days >= 0.0) {
                return Err(format!("store '{}': numbers cannot be negative", k.name));
            }
        }
        let p = &self.people;
        if !((0.0..=1.0).contains(&p.garden_share) && p.garden_heads >= 0.0) {
            return Err("people: garden_share must be from 0 to 1 and garden_heads not negative".into());
        }
        if !(0.0..1.0).contains(&p.hunger_from) {
            return Err("people: hunger_from must be from 0 to below 1".into());
        }
        if !self.goods.iter().all(|g| (0.0..=1.0).contains(&g.own_share)) {
            return Err("good: own_share must be from 0 to 1".into());
        }
        if !(p.comfort_most >= 1.0 && p.comfort_plenty > 0.0 && p.diet_dearer >= 1.0) {
            return Err("people: comfort_most and diet_dearer must be at least 1 and comfort_plenty positive".into());
        }
        if self.recipes.iter().any(|r| !(r.per_worker > 0.0 && r.per_worker.is_finite())) {
            return Err("recipe: per_worker must be positive".into());
        }
        let w = &self.labour;
        if !(w.workforce > 0.0 && w.workforce <= 1.0 && (0.0..=1.0).contains(&w.change_share) && (0.0..=1.0).contains(&w.shared_income) && (0.0..=1.0).contains(&w.cottage)) {
            return Err("labour: workforce must be above 0 and at most 1, change_share, shared_income and cottage from 0 to 1".into());
        }
        if !(0.0..=1.0).contains(&w.service_budget) {
            return Err("labour: service_budget must be from 0 to 1".into());
        }
        for x in &self.services {
            if x.per_worker <= 0.0 || x.fee_meals < 0.0 || x.per_load < 0.0 || x.demand.values().any(|&n| n < 0.0) {
                return Err(format!("service {}: per_worker must be positive, and nothing negative", x.name));
            }
            if usize::from(!x.demand.is_empty()) + usize::from(x.per_load > 0.0) + usize::from(x.houses.is_some()) + usize::from(x.post.is_some()) + usize::from(x.dealers.is_some()) != 1 {
                return Err(format!("service {}: give one of demand, per_load, houses, post or dealers", x.name));
            }
            if x.dealers.as_ref().is_some_and(|d| !((0.0..=1.0).contains(&d.share) && d.pay > 0.0 && d.pay.is_finite())) {
                return Err(format!("service {}: dealers' share must be from 0 to 1 and their pay above 0", x.name));
            }
            if let Some(p) = &x.post {
                let cuts = [p.bandits, p.stores_lost, p.extra_deaths];
                if !(p.per_head > 0.0 && p.per_head.is_finite() && cuts.iter().all(|c| (0.0..=1.0).contains(c))) {
                    return Err(format!("service {}: a post needs per_head above 0 and cuts from 0 to 1", x.name));
                }
            }
            if x.per_load <= 0.0 && x.dealers.is_none() && x.fee_meals <= 0.0 {
                return Err(format!("service {}: fee_meals must be positive", x.name));
            }
            if x.houses.as_ref().is_some_and(|h| !(0.0..=1.0).contains(&h.own_hands)) {
                return Err(format!("service {}: own_hands must be from 0 to 1", x.name));
            }
            if let Some(h) = &x.houses {
                if !(h.upkeep > 0.0 && h.build > 0.0 && (0.0..=1.0).contains(&h.budget) && h.keep_per_head.is_none_or(|x| x >= 0.0) && h.materials.values().all(|&n| n > 0.0)) {
                    return Err(format!("service {}: upkeep, build and materials must be positive, budget from 0 to 1", x.name));
                }
                if let Some(name) = h.materials.keys().find(|n| !self.goods.iter().any(|g| &g.name == *n)) {
                    return Err(format!("service {}: unknown good {name}", x.name));
                }
            }
            if let Some(name) = x.demand.keys().find(|n| !self.tiers.iter().any(|t| &t.name == *n)) {
                return Err(format!("service {}: unknown tier {name}", x.name));
            }
        }
        if let Some(o) = &self.ownership {
            let Some(tier) = self.tiers.iter().find(|t| t.name == o.owners) else {
                return Err(format!("ownership: unknown tier {}", o.owners));
            };
            if self.tiers.len() < 2 || !(tier.share > 0.0 && tier.share < 1.0) {
                return Err("ownership: the owners need a share between 0 and 1, and others to work".into());
            }
            let dated = &o.tithe_by_year;
            if dated.windows(2).any(|p| p[0].0 >= p[1].0) || dated.iter().any(|x| !(0.0..=1.0 - o.land_rent).contains(&x.1)) {
                return Err("ownership: tithe_by_year needs its years in order, and shares from 0 to what land_rent leaves".into());
            }
            if !(0.0..=1.0).contains(&o.rent_in_capital) {
                return Err("ownership: rent_in_capital must be from 0 to 1".into());
            }
            if !([o.capital_share, o.land_rent, o.tithe, o.tithe_at_home].iter().all(|x| (0.0..=1.0).contains(x)) && o.land_rent + o.tithe <= 1.0) {
                return Err("ownership: capital_share, land_rent, tithe and tithe_at_home must be from 0 to 1, rent and tithe together no more".into());
            }
        }
        if let Some(m) = &self.moving {
            let dated = &m.abroad;
            if !(0.0..=1.0).contains(&m.answer) || dated.windows(2).any(|p| p[0].0 >= p[1].0) || dated.iter().any(|x| !(0.0..=1.0).contains(&x.1)) {
                return Err("moving: answer and the shares abroad must be from 0 to 1, the years in order".into());
            }
        }
        if let Some(c) = &self.countryside {
            if let Some(name) = c.trades.iter().find(|n| self.recipes.iter().all(|r| r.name != **n)) {
                return Err(format!("countryside: unknown trade {name}"));
            }
            if let Some(name) = c.mills.iter().find(|n| self.recipes.iter().flat_map(|r| &r.upgrades).all(|u| u.name != **n)) {
                return Err(format!("countryside: unknown improvement {name}"));
            }
        }
        if let Some(c) = &self.crown {
            for dated in [&c.interest, &c.offices] {
                if dated.windows(2).any(|p| p[0].0 >= p[1].0) || dated.iter().any(|x| !(0.0..=1.0).contains(&x.1)) {
                    return Err("crown: interest and offices need their years in order, and shares from 0 to 1".into());
                }
            }
        }
        if let Some(v) = &self.investment {
            if self.ownership.is_none() {
                return Err("investment: needs [ownership], as owners pay for it".into());
            }
            let (w, k, r) = (&v.workshops, &v.stores, &v.room);
            let shares = [v.most_spent, w.wear_per_day, k.full, k.wear_per_day];
            if v.review_days == 0 || v.reserve_per_head < 0.0 || shares.iter().any(|x| !(0.0..=1.0).contains(x)) {
                return Err("investment: review_days must be above 0, shares from 0 to 1, the reserve not negative".into());
            }
            if ![w.step, w.cost_days, k.step, k.cost, r.stall_cost, r.berth_cost].iter().all(|&x| x > 0.0) || w.most_times < 1.0 {
                return Err("investment: steps and costs must be positive, and most_times at least 1".into());
            }
            if !(w.payback_days > 0.0 && r.turned_a_day >= 0.0 && r.turned_a_day.is_finite()) {
                return Err("investment: payback_days must be above 0 and turned_a_day not negative".into());
            }
            for (name, &n) in w.materials.iter().chain(&k.materials).chain(&r.materials) {
                if self.good_index(name).is_none() || n <= 0.0 {
                    return Err(format!("investment: unknown or empty material {name}"));
                }
            }
        }
        for r in &self.recipes {
            for u in &r.upgrades {
                if !(u.gain > 0.0 && u.gain.is_finite() && u.cost_days > 0.0 && u.cost_days.is_finite()) {
                    return Err(format!("{}: upgrade {} needs a gain and cost_days above 0", r.name, u.name));
                }
                if let Some((name, _)) = u.materials.iter().find(|(name, &n)| self.good_index(name).is_none() || !(n > 0.0)) {
                    return Err(format!("{}: upgrade {} has an unknown or empty material {name}", r.name, u.name));
                }
            }
        }
        let d = &self.market;
        if !(d.shelf_lives > 0.0 && d.shelf_lives.is_finite() && d.reserve_output >= 0.0 && d.reserve_output.is_finite()) {
            return Err("market: shelf_lives must be above 0 and reserve_output not negative".into());
        }
        if !((0.0..1.0).contains(&d.margin) && d.demand_days >= 1.0 && (0.0..=1.0).contains(&d.novelty_share)) {
            return Err("market: margin must be from 0 to below 1, demand_days at least 1, novelty_share from 0 to 1".into());
        }
        if !(d.stock_days > 0.0 && d.min_stock > 0.0 && d.scarcity_min > 0.0 && d.scarcity_max >= d.scarcity_min) {
            return Err("market: stock and scarcity numbers must be positive, max no less than min".into());
        }
        if !(d.glut_from >= 1.0 && d.glut_full > d.glut_from) {
            return Err("market: glut_from at least 1, and glut_full above it".into());
        }
        let shares = [d.worthless_price, d.makers_price, d.reserve_price, d.work_floor, d.work_margin, d.market_coin_per_head];
        if shares.iter().any(|x| !(*x >= 0.0 && x.is_finite())) || d.worthless_price <= 0.0 {
            return Err("market: prices and coin cannot be negative".into());
        }
        if !(d.coin_factor_min > 0.0 && d.coin_factor_max >= d.coin_factor_min) {
            return Err("market: coin factor limits must be positive and in order".into());
        }
        if d.people_per_stall == 0 || d.people_per_berth == 0 {
            return Err("market: people per stall and berth must be at least 1".into());
        }
        let r = &self.roads;
        if r.review_days == 0 || !(0.0..1.0).contains(&r.fade_per_day) {
            return Err("roads: review_days must be positive and fade_per_day below 1".into());
        }
        if !(r.track_traffic > 0.0 && r.road_traffic >= r.track_traffic) {
            return Err("roads: a road needs at least as much traffic as a track".into());
        }
        if !(r.road_cost > 0.0 && r.track_cost >= r.road_cost && r.track_cost <= 1.0) {
            return Err("roads: costs must fall from open country to track to road".into());
        }
        for g in &self.goods {
            if g.base_price <= 0.0 || g.bulk <= 0.0 || !(0.0..1.0).contains(&g.spoil) {
                return Err(format!("good {}: bad base_price, bulk or spoil", g.name));
            }
            let hex = g.color.strip_prefix('#').unwrap_or("");
            if hex.len() != 6 || u32::from_str_radix(hex, 16).is_err() {
                return Err(format!("good {}: color must look like #aabbcc", g.name));
            }
        }
        let known = |name: &String| {
            self.good_index(name).map(|_| ()).ok_or_else(|| format!("unknown good {name}"))
        };
        for r in &self.recipes {
            known(&r.output)?;
            r.inputs.keys().try_for_each(known)?;
            if r.per_head <= 0.0 || r.inputs.values().any(|&n| n <= 0.0) {
                return Err(format!("recipe {}: amounts must be positive", r.name));
            }
        }
        if self.tiers.is_empty() {
            return Err("need at least one household tier".into());
        }
        for kit in self.recipes.iter().filter_map(|r| r.kit.as_ref()) {
            known(&kit.good)?;
            if !(kit.need >= 0.0 && kit.need.is_finite() && kit.life_days >= 1.0 && (0.0..=1.0).contains(&kit.bare)) {
                return Err("kit: need must not be negative, life_days at least 1, bare from 0 to 1".into());
            }
        }
        for tier in &self.tiers {
            tier.goods.keys().try_for_each(known)?;
            tier.diet.keys().try_for_each(known)?;
            let food = |name: &String| self.goods.iter().any(|g| &g.name == name && g.food > 0.0);
            for (name, dated) in &tier.goods_by_year {
                if !tier.goods.contains_key(name) || dated.iter().any(|x| !(x.1 >= 0.0 && x.1.is_finite())) || dated.windows(2).any(|x| x[0].0 >= x[1].0) {
                    return Err(format!("tier {}: goods_by_year must be amounts in order of years, of goods it wants", tier.name));
                }
            }
            if !(tier.diet.keys().all(food) && tier.diet.values().all(|&x| x >= 0.0) && tier.diet.values().sum::<f64>() <= 1.0) {
                return Err(format!("tier {}: diet must share out the meals among foods", tier.name));
            }
            let spent_on = |name: &String| name == "services" || tier.goods.contains_key(name);
            if !tier.spend.is_empty() && !(tier.spend.keys().all(spent_on) && tier.spend.values().all(|&x| x >= 0.0) && tier.spend.values().sum::<f64>() > 0.0) {
                return Err(format!("tier {}: spend must weigh its goods and services", tier.name));
            }
        }
        let shares: f64 = self.tiers.iter().map(|t| t.share).sum();
        if (shares - 1.0).abs() > 1e-6 {
            return Err(format!("tier shares add to {shares}, not 1"));
        }
        Ok(())
    }
}

/// Lays `over` on `base`. Tables merge key by key. Lists of named tables, such
/// as goods and recipes, merge by name, new names being added. Anything else is
/// replaced. An entry named "*" is laid over every entry of the list, and one
/// with `if_present` is dropped if the list has none by its name.
fn overlay(base: &mut toml::Value, over: toml::Value) {
    use toml::Value;
    match (base, over) {
        (Value::Table(base), Value::Table(over)) => {
            for (key, value) in over {
                match base.get_mut(&key) {
                    Some(held) => overlay(held, value),
                    None => {
                        base.insert(key, value);
                    }
                }
            }
        }
        (Value::Array(base), Value::Array(over)) if over.iter().all(|v| v.get("name").is_some()) => {
            for value in over {
                // "*" speaks to every one there is.
                if value.get("name").and_then(Value::as_str) == Some("*") {
                    for held in base.iter_mut() {
                        let mut rest = value.clone();
                        if let Some(rest) = rest.as_table_mut() {
                            rest.remove("name");
                        }
                        overlay(held, rest);
                    }
                    continue;
                }
                // One marked `if_present` changes what an era has, and adds nothing.
                let mut value = value;
                let only_change = value.as_table_mut().and_then(|t| t.remove("if_present")).is_some();
                match base.iter_mut().find(|held| held.get("name") == value.get("name")) {
                    Some(held) => overlay(held, value),
                    None if !only_change => base.push(value),
                    None => {}
                }
            }
        }
        (base, over) => *base = over,
    }
}

/// Renames every string and key that matches, throughout.
fn rename(value: &mut toml::Value, names: &toml::Table) {
    use toml::Value;
    let new = |old: &str| names.get(old).and_then(Value::as_str).map(str::to_string);
    match value {
        Value::String(s) => {
            if let Some(n) = new(s) {
                *s = n;
            }
        }
        Value::Array(list) => list.iter_mut().for_each(|v| rename(v, names)),
        Value::Table(table) => {
            *table = std::mem::take(table)
                .into_iter()
                .map(|(key, mut v)| {
                    rename(&mut v, names);
                    (new(&key).unwrap_or(key), v)
                })
                .collect();
        }
        _ => {}
    }
}

fn household_coin() -> f64 {
    crate::HOUSEHOLD_CASH_PER_HEAD
}

fn workshop_cash() -> f64 {
    crate::WORKSHOP_CASH
}

fn yes() -> bool {
    true
}

#[cfg(test)]
mod spending {
    use super::Config;

    #[test]
    fn a_good_added_to_a_basket_has_a_share_of_the_coin() {
        let pack = include_str!("../../../packs/northern_1400.toml");
        let layers = [include_str!("../../../trials/owners/candidate.toml"), include_str!("../../../trials/hearth_fuel.toml")];
        let c = Config::parse_layers(pack, &layers).unwrap();
        let timber = c.good_index("timber").unwrap();
        for t in c.tiers.iter().filter(|t| !t.spend.is_empty()) {
            let k = t.good_ids.iter().position(|g| g.0 == timber).unwrap();
            assert!(t.spend_goods[k] > 0.0 && t.spend_goods[k] < 0.5, "{}: {}", t.name, t.spend_goods[k]);
        }
    }

    #[test]
    fn a_want_with_dates_grows_and_takes_its_share_of_the_coin() {
        let pack = include_str!("../../../packs/northern_1400.toml");
        let layer = "[[tier]]\nname = \"*\"\ngoods = { timber = 0.0 }\ngoods_by_year = { timber = [[1500, 0.0], [1600, 0.5]] }\n";
        let mut c = Config::parse_layers(pack, &[include_str!("../../../trials/owners/candidate.toml"), layer]).unwrap();
        let timber = c.good_index("timber").unwrap();
        let mut at = |year| {
            c.date_wants(year);
            let t = c.tiers.iter().find(|t| !t.spend.is_empty()).unwrap();
            let k = t.good_ids.iter().position(|g| g.0 == timber).unwrap();
            (t.good_ids[k].1, t.spend_goods[k], t.spend_goods.iter().sum::<f64>() + t.spend_services.unwrap())
        };
        assert_eq!(at(1500), (0.0, 0.0, at(1500).2));
        let (amount, share, all) = at(1550);
        assert!((amount - 0.25).abs() < 1e-9 && share > 0.0 && (all - 1.0).abs() < 1e-9, "{amount} {share} {all}");
        assert!(at(1600).1 > share);
    }
}
