//! Per good: what is wanted, made and had, why the rest was not, and what it
//! costs. Per workshop: what holds it back.
//!
//! Usage: cargo run --release -p sim-core --example diagnose -- PACK [OVERLAY...]
//! Options: `--seeds N` (4), `--years N` (30), `--window N` (5),
//! `--at 1600,1870` (calendar years to report at, the run going to the last),
//! `--towns all,small,large,upland,sea,river,new` (these kinds of town side by side
//! as well, in the figures that are kept for each town).
//!
//! Each world's figures are kept in target/partial as it ends, and used again by
//! the same program asked the same thing, so a run cut short goes on from there.

use serde::{Deserialize, Serialize};
use sim_core::config::Config;
use sim_core::{Terrain, World};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

/// Days between looks.
const EVERY: u64 = 10;

/// Sums over one window of one world.
#[derive(Clone, Serialize, Deserialize)]
struct Window {
    year: i64,
    people: f64,
    food: f64,
    other: f64,
    /// Per good: wanted, made, short for coin, short of stock, price over
    /// usual, share of towns bare.
    goods: Vec<[f64; 6]>,
    /// Per kind of workshop: shop-looks, made a day, held back by hands, by
    /// the share a head, by inputs, standing nearly idle.
    works: Vec<[f64; 6]>,
    /// Basket met by value at usual prices, food left out.
    basket: f64,
    /// Workers a day on the land for food and fibre, in industry, and in
    /// services and carrying.
    sector: [f64; 3],
    /// Per good: brought from over the sea a day, and the most that could be.
    abroad: Vec<[f64; 2]>,
    /// Per kind of workshop: shops, and shops with at least 1, 2 and 3 upgrades,
    /// and what the land would allow a day.
    gear: Vec<[f64; 5]>,
    /// Per kind of workshop, the share of its shops with each upgrade.
    named: Vec<Vec<f64>>,
    gini: [f64; 2],
    /// Share of household spending on each good, and last on services: those
    /// who work, then owners.
    spending: [Vec<f64>; 2],
    /// Share of meals missed as there was no food on sale, and for want of coin.
    missed: [f64; 2],
    /// People and meals had, by what they live on: land, crafts, services, and
    /// owning.
    fed_by: [[f64; 2]; 4],
    /// Births, then deaths of hunger, of sickness and calamity, and others, a
    /// year for each thousand people.
    vital: [f64; 4],
    /// People and meals missed by trade, services and owners last.
    hungry: Vec<[f64; 2]>,
    /// Owners by size of town (under 100, 300, 1,000 people, and over): people,
    /// meals had, days of food their takings buy, and days their purse buys.
    owners: [[f64; 4]; 4],
    /// People living where each public work stands.
    built: Vec<f64>,
    /// Coin held, by holder as `HOLDERS` names them.
    held: [f64; HOLDERS.len()],
    /// Coin households spend a day: those who work, then owners.
    outlay: [f64; 2],
    kinds: [Kind; KINDS.len()],
    /// What the world makes, in times its first year, and coin struck so far.
    grown: [f64; 2],
}

/// Kinds of town to set side by side. A town stays in the kind it began in, so
/// that a village that grows is not lost to the villages.
const KINDS: [&str; 7] = ["all", "small", "large", "upland", "sea", "river", "new"];

fn kinds(w: &World, s: usize, opening: usize) -> [bool; KINDS.len()] {
    let town = &w.settlements[s];
    if s >= opening {
        return [true, false, false, false, false, false, true];
    }
    let village = w.config.map.ranks.iter().map(|r| r.population[1]).min().unwrap_or(150);
    let tiles = &w.holdings[s].tiles;
    let high = tiles.iter().filter(|&&t| matches!(w.map.at(t), Terrain::Hills | Terrain::Mountain)).count();
    let small = town.population <= village;
    let (x, y) = w.map.xy(town.tile);
    let near = |(dx, dy): (i64, i64)| {
        let (x, y) = (x + dx, y + dy);
        x >= 0 && y >= 0 && (x as usize) < w.map.width && (y as usize) < w.map.height && w.map.at(y as usize * w.map.width + x as usize) == Terrain::Sea
    };
    let by_sea = town.harbour && (-1..=1).any(|dx| (-1..=1).any(|dy| near((dx, dy))));
    [true, small, !small, 3 * high >= tiles.len().max(1), by_sea, town.harbour && !by_sea, false]
}

const MEASURES: [&str; 23] = [
    "towns", "deserted %", "people", "people, x day 0", "food met %", "other needs met %", "missed for coin, % of meals",
    "born per 1,000", "died of hunger", "died otherwise", "owners, % of people", "shops nearly idle %",
    "food price x", "other prices x", "coin a head: who work", "owners", "markets", "markets' debts", "workshops", "town chests", "moved in, net, per 1,000",
    "without a roof %", "without a place at work %",
];

/// Sums for one kind of town over a window. The first four are of the state at
/// the looks, the rest weigh towns by their people unless `show` says not.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
struct Kind {
    looks: f64,
    began: f64,
    x: [f64; MEASURES.len()],
    shops: f64,
    markets: f64,
}

impl Kind {
    fn add(&mut self, w: &World, s: usize) {
        let town = &w.settlements[s];
        let people = f64::from(town.population);
        self.x[0] += 1.0;
        self.began += f64::from(town.founders);
        if town.population == 0 {
            self.x[1] += 1.0;
            return;
        }
        self.x[2] += people;
        self.x[4] += town.fed * people;
        self.x[5] += town.supplied * people;
        self.x[6] += town.missed_no_money;
        self.x[10] += w.owners(s).map_or(0.0, |k| town.groups[k].people);
        self.shops += town.sites.len() as f64;
        self.x[11] += town.sites.iter().filter(|x| x.level <= 0.15).count() as f64;
        self.markets += 1.0;
        let over = |food: bool| {
            let kind: Vec<f64> = (0..town.stock.len()).filter(|&g| town.used[g] && (w.config.goods[g].food > 0.0) == food).map(|g| w.price(s, g) / w.config.goods[g].base_price).collect();
            kind.iter().sum::<f64>() / kind.len().max(1) as f64
        };
        self.x[12] += over(true);
        self.x[13] += over(false);
        let own = w.owners(s).map_or(0.0, |k| town.groups[k].purse);
        self.x[14] += town.household_cash - own;
        self.x[15] += own;
        self.x[16] += town.market_cash.max(0.0);
        self.x[17] += town.market_cash.min(0.0);
        self.x[18] += town.sites.iter().map(|x| x.cash).sum::<f64>();
        self.x[19] += town.treasury;
        self.x[21] += (people - town.houses * w.config.people.house_size).max(0.0);
        // With their families, as groups are.
        self.x[22] += (0..town.sites.len().min(town.groups.len())).map(|k| (town.groups[k].people - w.places(s, k) / w.config.labour.workforce).max(0.0)).sum::<f64>();
    }

    /// The measures as `MEASURES` names them.
    fn show(&self) -> [f64; MEASURES.len()] {
        let (looks, people) = (self.looks.max(1.0), self.x[2].max(1.0));
        std::array::from_fn(|i| match i {
            0 | 2 => self.x[i] / looks,
            1 => 100.0 * self.x[1] / self.x[0].max(1.0),
            3 => self.x[2] / self.began.max(1.0),
            4..=6 | 10 | 21 | 22 => 100.0 * self.x[i] / people,
            // Already a year for each thousand.
            7..=9 | 20 => self.x[i],
            11 => 100.0 * self.x[i] / self.shops.max(1.0),
            12 | 13 => self.x[i] / self.markets.max(1.0),
            _ => self.x[i] / people,
        })
    }
}

const HOLDERS: [&str; 9] = ["those who work", "owners", "markets", "markets' debts", "workshops", "traders", "town chests", "lords and realm", "abroad"];

/// Who holds the coin of the world. The parts add up to all of it.
fn holders(w: &World) -> [f64; HOLDERS.len()] {
    let mut held = [0.0; HOLDERS.len()];
    for (s, town) in w.settlements.iter().enumerate() {
        if town.outside.is_some() {
            held[8] += town.market_cash + town.household_cash + town.treasury;
        } else {
            let own = w.owners(s).map_or(0.0, |k| town.groups[k].purse);
            held[0] += town.household_cash - own;
            held[1] += own;
            held[2] += town.market_cash.max(0.0);
            held[3] += town.market_cash.min(0.0);
            held[6] += town.treasury;
        }
        held[4] += town.sites.iter().map(|x| x.cash).sum::<f64>();
        held[5] += town.merchants.cash;
    }
    held[5] += w.traders.iter().map(|t| t.cash).sum::<f64>() + w.freight_due();
    held[7] = w.treasury + w.lords.iter().map(|l| l.purse).sum::<f64>();
    held
}

/// Land work that is not farming, herding, hunting or fishing.
fn totals(w: &World) -> [Vec<f64>; 5] {
    let t = &w.totals;
    [t.wanted_goods.clone(), t.made.clone(), t.short_no_coin.clone(), t.short_no_stock.clone(), t.imported.clone()]
}

fn run(config: Config, at: &[i64], window: u64) -> Vec<Window> {
    let mut w = World::new(config);
    w.headless = true;
    let year_days = w.config.seasons.year_days;
    let start = w.config.scenery.year;
    let (goods, recipes) = (w.config.goods.len(), w.config.recipes.len());
    let mut out = Vec::new();
    let opening = w.settlements.len();
    let kind_of: Vec<_> = (0..opening).map(|s| kinds(&w, s, opening)).collect();
    let kind_of = |w: &World, s: usize| kind_of.get(s).copied().unwrap_or_else(|| kinds(w, s, opening));
    let lives = |w: &World| -> [[f64; 4]; KINDS.len()] {
        let mut sums = [[0.0; 4]; KINDS.len()];
        for (s, t) in w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none()) {
            for (sum, _) in sums.iter_mut().zip(kind_of(w, s)).filter(|(_, is)| *is) {
                *sum = [sum[0] + f64::from(t.born), sum[1] + t.deaths_by[0], sum[2] + t.deaths_by[1] + t.deaths_by[2], sum[3] + f64::from(t.moved_in) - f64::from(t.moved_out)];
            }
        }
        sums
    };
    for &year in at {
        let end = (year - start).max(1) as u64 * year_days;
        let begin = end.saturating_sub(window * year_days).max(w.day);
        while w.day < begin {
            w.step();
        }
        let before = totals(&w);
        let vital = |w: &World| {
            let all = |f: &dyn Fn(&sim_core::Settlement) -> f64| w.settlements.iter().map(f).sum::<f64>();
            [all(&|t| f64::from(t.born)), all(&|t| t.deaths_by[0]), all(&|t| t.deaths_by[1]), all(&|t| t.deaths_by[2])]
        };
        let vital_before = vital(&w);
        let lives_before = lives(&w);
        let spent = |w: &World, k: usize| [w.totals.spent[k].clone(), vec![w.totals.spent_services[k]]].concat();
        let spent_before = [spent(&w, 0), spent(&w, 1)];
        let mut sum = Window { year, people: 0.0, food: 0.0, other: 0.0, goods: vec![[0.0; 6]; goods], works: vec![[0.0; 6]; recipes], basket: 0.0, sector: [0.0; 3], abroad: vec![[0.0; 2]; goods], gear: vec![[0.0; 5]; recipes], named: w.config.recipes.iter().map(|r| vec![0.0; r.upgrades.len()]).collect(), gini: [0.0; 2], spending: Default::default(), missed: [0.0; 2], fed_by: [[0.0; 2]; 4], vital: [0.0; 4], hungry: Vec::new(), owners: [[0.0; 4]; 4], built: Vec::new(), held: [0.0; HOLDERS.len()], outlay: [0.0; 2], kinds: [Kind::default(); KINDS.len()], grown: [0.0; 2] };
        sum.built = vec![0.0; w.config.works.len()];
        sum.hungry = vec![[0.0; 2]; w.config.recipes.len() + w.config.services.len() + 1];
        let (mut looks, mut towns) = (0.0f64, 0.0f64);
        while w.day < end {
            w.step();
            if w.day % EVERY != 0 {
                continue;
            }
            looks += 1.0;
            sum.kinds.iter_mut().for_each(|k| k.looks += 1.0);
            for s in (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()) {
                sum.kinds.iter_mut().zip(kind_of(&w, s)).filter(|(_, is)| *is).for_each(|(k, _)| k.add(&w, s));
            }
            let held = holders(&w);
            debug_assert!((held.iter().sum::<f64>() - w.total_money()).abs() < 1.0);
            sum.held.iter_mut().zip(held).for_each(|(all, x)| *all += x);
            sum.gini[0] += w.coin_gini();
            sum.gini[1] += w.household_coin_gini();
            sum.sector.iter_mut().zip(w.hands_by_work()).for_each(|(a, b)| *a += b);
            for (s, town) in w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none() && t.population > 0) {
                let people = f64::from(town.population);
                towns += 1.0;
                sum.people += people;
                sum.food += town.fed * people;
                for (have, &built) in sum.built.iter_mut().zip(&town.works) {
                    *have += if built >= 1.0 { people } else { 0.0 };
                }
                sum.missed[0] += town.missed_no_food;
                sum.missed[1] += town.missed_no_money;
                for (k, group) in town.groups.iter().enumerate() {
                    let kind = match town.sites.get(k) {
                        _ if w.owners(s) == Some(k) => 3,
                        Some(site) => usize::from(w.config.recipes[site.recipe].land.is_empty()),
                        None => 2,
                    };
                    sum.fed_by[kind][0] += group.people;
                    sum.fed_by[kind][1] += group.people * group.fed;
                    let trade = town.sites.get(k).map_or(w.config.recipes.len() + k - town.sites.len(), |site| site.recipe);
                    sum.hungry[trade][0] += group.people;
                    sum.hungry[trade][1] += group.people * (1.0 - group.fed);
                    if kind == 3 {
                        let day = (0..goods).filter(|&g| w.config.goods[g].food > 0.0 && town.stock[g] > 1e-6).map(|g| w.price(s, g) / w.config.goods[g].food).fold(f64::INFINITY, f64::min);
                        if day.is_finite() && day > 0.0 {
                            let size = [100.0, 300.0, 1000.0].iter().filter(|&&n| people >= n).count();
                            let own = &mut sum.owners[size];
                            own[0] += group.people;
                            own[1] += group.people * group.fed;
                            own[2] += group.people * group.earns / day;
                            own[3] += group.purse / day;
                        }
                    }
                }
                sum.other += town.supplied * people;
                for g in 0..goods {
                    sum.goods[g][4] += w.price(s, g) / w.config.goods[g].base_price;
                    if town.stock[g] < 0.5 {
                        sum.goods[g][5] += 1.0;
                    }
                }
                for (k, site) in town.sites.iter().enumerate() {
                    let r = &w.config.recipes[site.recipe];
                    let gear = &mut sum.gear[site.recipe];
                    gear[0] += 1.0;
                    for n in 1..=3 {
                        gear[n] += f64::from(u8::from(site.tech() >= n));
                    }
                    for (n, had) in sum.named[site.recipe].iter_mut().enumerate() {
                        *had += f64::from(u8::from(site.has(n)));
                    }
                    gear[4] += w.land_room(s, site.recipe).unwrap_or(0.0);
                    let row = &mut sum.works[site.recipe];
                    row[0] += 1.0;
                    row[1] += site.made;
                    let hands = w.workers(s, k) * w.per_worker(s, site.recipe);
                    let short_input = r.inputs.iter().any(|(name, &need)| {
                        let g = w.config.good_index(name).expect("an input");
                        let other = r.substitutes.get(name).map_or(0.0, |x| town.stock[w.config.good_index(&x.0).expect("a stand-in")]);
                        town.stock[g] + other < need
                    });
                    if short_input && site.made < site.capacity * 0.5 {
                        row[4] += 1.0;
                    } else if site.level <= 0.15 {
                        row[5] += 1.0;
                    } else if hands < site.capacity * 0.85 {
                        row[2] += 1.0;
                    } else if r.land.is_empty() && site.capacity >= r.per_head * people * 0.95 {
                        row[3] += 1.0;
                    }
                }
            }
        }
        let after = totals(&w);
        let days = (w.day - begin).max(1) as f64;
        for g in 0..goods {
            for (k, column) in [0, 1, 2, 3].into_iter().enumerate() {
                sum.goods[g][column] = (after[k][g] - before[k][g]) / days;
            }
            sum.goods[g][4] /= towns.max(1.0);
            sum.goods[g][5] /= towns.max(1.0);
        }
        for row in &mut sum.works {
            row[1] /= looks;
        }
        // Shops and land are averaged over the looks; upgrades are a share of
        // all the shops seen.
        for (row, named) in sum.gear.iter().zip(&mut sum.named) {
            named.iter_mut().for_each(|had| *had /= row[0].max(1.0));
        }
        for row in &mut sum.gear {
            for n in 1..=3 {
                row[n] /= row[0].max(1.0);
            }
            row[0] /= looks;
            row[4] /= looks;
        }
        sum.sector.iter_mut().for_each(|v| *v /= looks);
        sum.gini.iter_mut().for_each(|v| *v /= looks);
        sum.held.iter_mut().for_each(|v| *v /= looks);
        let mut dear = vec![0.0; goods];
        for tier in &w.config.tiers {
            for name in tier.goods.keys() {
                if let Some(g) = w.config.good_index(name).filter(|&g| w.config.goods[g].food == 0.0) {
                    dear[g] = w.config.goods[g].base_price;
                }
            }
        }
        let (mut had, mut all) = (0.0, 0.0);
        for g in 0..goods {
            let wanted = after[0][g] - before[0][g];
            let short = after[2][g] - before[2][g] + after[3][g] - before[3][g];
            had += (wanted - short) * dear[g];
            all += wanted * dear[g];
        }
        sum.basket = had / f64::max(all, 1e-9);
        for (g, good) in w.config.goods.iter().enumerate() {
            let cap: f64 = w.config.outside.iter().filter_map(|m| m.goods.get(&good.name)).filter(|o| o.open_in(w.year())).map(|o| o.a_day(w.year(), 1.0)).sum();
            sum.abroad[g] = [(after[4][g] - before[4][g]) / days, cap];
        }
        for k in 0..2 {
            let paid: Vec<f64> = spent(&w, k).iter().zip(&spent_before[k]).map(|(b, a)| b - a).collect();
            let all = paid.iter().sum::<f64>().max(1e-9);
            sum.outlay[k] = paid.iter().sum::<f64>() / days;
            sum.spending[k] = paid.iter().map(|x| x / all).collect();
        }
        sum.food /= sum.people.max(1.0);
        sum.missed.iter_mut().for_each(|v| *v /= sum.people.max(1.0));
        sum.other /= sum.people.max(1.0);
        sum.people /= looks;
        let years = days / year_days as f64;
        for (kind, (now, then)) in sum.kinds.iter_mut().zip(lives(&w).iter().zip(lives_before)) {
            for (i, at) in [7, 8, 9, 20].into_iter().enumerate() {
                kind.x[at] = 1000.0 * (now[i] - then[i]) / years / (kind.x[2] / looks).max(1.0);
            }
        }
        for (rate, (now, then)) in sum.vital.iter_mut().zip(vital(&w).iter().zip(vital_before)) {
            *rate = 1000.0 * (now - then) / years / sum.people.max(1.0);
        }
        sum.grown = [w.output_grown(), w.totals.minted];
        out.push(sum);
    }
    out
}

#[derive(Serialize, Deserialize)]
struct Kept {
    windows: Vec<Window>,
}

fn kept(path: &Path) -> Option<Vec<Window>> {
    toml::from_str::<Kept>(&std::fs::read_to_string(path).ok()?).ok().map(|k| k.windows)
}

fn keep(path: &Path, windows: Vec<Window>) -> Vec<Window> {
    let kept = Kept { windows };
    // Whole or not at all.
    let part = path.with_extension("part");
    let written = toml::to_string(&kept).map_err(|e| e.to_string()).and_then(|text| std::fs::write(&part, text).and_then(|()| std::fs::rename(&part, path)).map_err(|e| e.to_string()));
    if let Err(e) = written {
        eprintln!("cannot keep {}: {e}; a run cut short would start again", path.display());
    }
    kept.windows
}

fn main() {
    let (mut files, mut at, mut seeds, mut years, mut window) = (Vec::new(), Vec::new(), 4u64, 30i64, 5u64);
    let mut towns: Vec<usize> = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut next = || args.next().expect("a value after the option");
        match arg.as_str() {
            "--seeds" => seeds = next().parse().expect("a number"),
            "--years" => years = next().parse().expect("a number"),
            "--towns" => towns = next().split(',').map(|k| KINDS.iter().position(|x| *x == k.trim()).unwrap_or_else(|| panic!("--towns takes {}", KINDS.join(", ")))).collect(),
            "--window" => window = next().parse().expect("a number"),
            "--at" => at = next().split(',').map(|y| y.trim().parse::<i64>().expect("a year")).collect(),
            _ => files.push(std::fs::read_to_string(&arg).unwrap_or_else(|e| panic!("{arg}: {e}"))),
        }
    }
    let layers: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let config = Config::parse_layers(&files[0], &layers).expect("the pack and what is laid over it");
    if at.is_empty() {
        at.push(config.scenery.year + years);
    }
    // Another program, pack, trial or set of years is another run.
    let mut hash = DefaultHasher::new();
    std::env::current_exe().and_then(std::fs::read).expect("this program").hash(&mut hash);
    (&files, &at, window).hash(&mut hash);
    let partial = PathBuf::from(format!("target/partial/diagnose-{:016x}", hash.finish()));
    std::fs::create_dir_all(&partial).unwrap_or_else(|e| eprintln!("{}: {e}", partial.display()));
    let runs: Vec<Vec<Window>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (1..=seeds)
            .map(|seed| {
                let (mut config, at) = (config.clone(), &at);
                config.on_map(seed, 0);
                let path = partial.join(seed.to_string());
                scope.spawn(move || kept(&path).unwrap_or_else(|| keep(&path, run(config, at, window))))
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("a world")).collect()
    });
    let n = runs.len() as f64;
    for c in 0..at.len() {
        let mean = |f: &dyn Fn(&Window) -> f64| runs.iter().map(|r| f(&r[c])).sum::<f64>() / n;
        println!("\n=== {} ({seeds} worlds, last {window} years): {:.0} people, food {:.1}%, other needs {:.1}%", runs[0][c].year, mean(&|w| w.people), 100.0 * mean(&|w| w.food), 100.0 * mean(&|w| w.other));
        let each: Vec<String> = runs.iter().map(|r| format!("{:.0} ({:.1}%)", r[c].people, 100.0 * r[c].food)).collect();
        println!("each world, people (food met): {}", each.join(", "));
        if !towns.is_empty() {
            // A world with no such town, or none left, has nothing to say of it.
            println!("{:<30}{}", "kinds of town, as they began", towns.iter().map(|&k| format!("{:>10}", KINDS[k])).collect::<String>());
            for (i, name) in MEASURES.iter().enumerate() {
                let row = towns.iter().map(|&k| {
                    let has: Vec<f64> = runs.iter().map(|r| r[c].kinds[k]).filter(|x| if i < 2 { x.looks > 0.0 } else { x.x[2] > 0.0 }).map(|x| x.show()[i]).collect();
                    if has.is_empty() || (i == 3 && KINDS[k] == "new") { format!("{:>10}", "-") } else { format!("{:>10.*}", if i == 3 { 2 } else { 1 }, has.iter().sum::<f64>() / has.len() as f64) }
                });
                println!("{name:<30}{}", row.collect::<String>());
            }
        }
        println!("meals missed: {:.1}% for lack of food on sale, {:.1}% for lack of coin", 100.0 * mean(&|w| w.missed[0]), 100.0 * mean(&|w| w.missed[1]));
        let v = |k: usize| mean(&|w| w.vital[k]);
        println!("a year per 1,000: born {:.1}; died of hunger {:.1}, of sickness and calamity {:.1}, otherwise {:.1}", v(0), v(1), v(2), v(3));
        let peopled = mean(&|w| w.hungry.iter().map(|h| h[0]).sum::<f64>()).max(1e-9);
        let stand: Vec<String> = config.works.iter().enumerate().map(|(i, x)| format!("{} {:.0}%", x.name, 100.0 * mean(&|w| w.built[i]) / peopled)).collect();
        println!("people living where it stands: {}", stand.join(", "));
        let fed = |k: usize| 100.0 * mean(&|w| w.fed_by[k][1] / w.fed_by[k][0].max(1e-9));
        println!("food met by living: land {:.1}%, crafts {:.1}%, services {:.1}%, owners {:.1}%", fed(0), fed(1), fed(2), fed(3));
        let all = mean(&|w| w.hungry.iter().map(|h| h[0]).sum::<f64>()).max(1e-9);
        let mut trades: Vec<(String, f64, f64)> = (0..runs[0][c].hungry.len())
            .map(|i| {
                let name = config.recipes.get(i).map(|r| r.name.clone()).or(config.services.get(i.wrapping_sub(config.recipes.len())).map(|x| x.name.clone()));
                (name.unwrap_or("owners".into()), 100.0 * mean(&|w| w.hungry[i][0]) / all, 100.0 * mean(&|w| w.hungry[i][1]) / all)
            })
            .collect();
        trades.sort_by(|a, b| b.2.total_cmp(&a.2));
        let named: Vec<String> = trades.iter().take(9).map(|(n, p, m)| format!("{n} {m:.2} of {p:.0}")).collect();
        println!("meals missed, points of all meals, of each one's share of people: {}", named.join(", "));
        for (k, size) in ["under 100", "100 to 300", "300 to 1,000", "over 1,000"].iter().enumerate() {
            let own = |j: usize| mean(&|w| w.owners[k][j]);
            if own(0) > 0.0 {
                println!("owners in towns {size}: {:.1}% of all people, fed {:.1}%, takings buy {:.1} days' food, purse {:.0} days'", 100.0 * own(0) / all, 100.0 * own(1) / own(0), own(2) / own(0), own(3) / own(0));
            }
        }
        println!("{:<14} {:>8} {:>8} {:>6} {:>8} {:>8} {:>6} {:>7}", "good", "want/d", "made/d", "had%", "no coin%", "no stk%", "bare%", "price x");
        for (g, good) in config.goods.iter().enumerate() {
            let x = |k: usize| mean(&|w| w.goods[g][k]);
            let (wanted, made) = (x(0), x(1));
            if wanted < 0.01 && made < 0.01 {
                continue;
            }
            let share = |k: usize| if wanted > 0.0 { 100.0 * x(k) / wanted } else { 0.0 };
            let had = if wanted > 0.0 { format!("{:.0}", 100.0 - share(2) - share(3)) } else { "-".into() };
            println!("{:<14} {wanted:>8.1} {made:>8.1} {had:>6} {:>8.0} {:>8.0} {:>6.0} {:>7.2}", good.name, share(2), share(3), 100.0 * x(5), x(4));
        }
        println!("{:<16} {:>8} {:>7} {:>9} {:>7} {:>6}", "workshop", "made/d", "hands%", "per head%", "input%", "idle%");
        for (r, recipe) in config.recipes.iter().enumerate() {
            let x = |k: usize| mean(&|w| w.works[r][k]);
            let looks = x(0);
            if looks < 1.0 {
                continue;
            }
            println!("{:<16} {:>8.1} {:>7.0} {:>9.0} {:>7.0} {:>6.0}", recipe.name, x(1), 100.0 * x(2) / looks, 100.0 * x(3) / looks, 100.0 * x(4) / looks, 100.0 * x(5) / looks);
        }
        println!("basket met by value, food left out: {:.1}%", 100.0 * mean(&|w| w.basket));
        let workers: f64 = (0..3).map(|k| mean(&|w| w.sector[k])).sum();
        let share = |k: usize| 100.0 * mean(&|w| w.sector[k]) / workers.max(1e-9);
        println!("work: the land, woods and sea {:.0}%, industry, mining and building {:.0}%, services and carrying {:.0}%", share(0), share(1), share(2));
        for (k, who) in ["those who work", "owners"].iter().enumerate() {
            let part = |g: usize| 100.0 * mean(&|w| w.spending[k][g]);
            let food: f64 = (0..config.goods.len()).filter(|&g| config.goods[g].food > 0.0).map(part).sum();
            let rest: String = (0..config.goods.len()).filter(|&g| config.goods[g].food == 0.0 && part(g) >= 0.05).map(|g| format!(", {} {:.1}%", config.goods[g].name, part(g))).collect();
            println!("spending of {who}: food {food:.0}%{rest}, services {:.1}%", part(config.goods.len()));
        }
        let heads = mean(&|w| w.people).max(1.0);
        let held: Vec<String> = HOLDERS.iter().enumerate().map(|(k, who)| format!("{who} {:.1}", mean(&|w| w.held[k]) / heads)).collect();
        println!("coin a head held by: {}; all {:.1}", held.join(", "), mean(&|w| w.held.iter().sum::<f64>()) / heads);
        println!("coin a head spent by households a day: those who work {:.3}, owners {:.3}", mean(&|w| w.outlay[0]) / heads, mean(&|w| w.outlay[1]) / heads);
        println!("made in a year at usual prices, x the first year: {:.2}; coin struck so far, a head: {:.1}", mean(&|w| w.grown[0]), mean(&|w| w.grown[1]) / heads);
        println!("coin Gini: everyone {:.2}, households only {:.2}", mean(&|w| w.gini[0]), mean(&|w| w.gini[1]));
        println!("{:<16} {:>6} {:>5} {:>5} {:>5} {:>10}", "upgrades", "shops", "1+%", "2+%", "3+%", "land/d");
        for (r, recipe) in config.recipes.iter().enumerate() {
            let x = |k: usize| mean(&|w| w.gear[r][k]);
            if x(0) < 0.01 || (recipe.upgrades.is_empty() && recipe.land.is_empty()) {
                continue;
            }
            let land = if recipe.land.is_empty() { "-".into() } else { format!("{:.0}", x(4)) };
            println!("{:<16} {:>6.0} {:>5.0} {:>5.0} {:>5.0} {land:>10}", recipe.name, x(0), 100.0 * x(1), 100.0 * x(2), 100.0 * x(3));
            for (n, upgrade) in recipe.upgrades.iter().enumerate() {
                let since = if upgrade.from_year > 0 { format!(", from {}", upgrade.from_year) } else { String::new() };
                println!("    {}{since}: {:.0}% of them", upgrade.name, 100.0 * mean(&|w| w.named[r][n]));
            }
        }
        for (g, good) in config.goods.iter().enumerate() {
            let x = |k: usize| mean(&|w| w.abroad[g][k]);
            if x(1) > 0.0 {
                println!("from over the sea: {:<14} {:>8.1} a day, listed at most {:.1} a day", good.name, x(0), x(1));
            }
        }
    }
}
