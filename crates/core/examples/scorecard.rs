//! How worlds turn out over many maps, and what a change does to them.
//!
//!     cargo run --release -p sim-core --example scorecard
//!     cargo run --release -p sim-core --example scorecard -- change.toml
//!
//! A change is a TOML file that says only what differs, as a region does. Each
//! map is then run with and without it, and the two are compared map by map,
//! as that cancels most of the difference between one map and another.
//!
//! Options: `--pack FILE` (default packs/northern_1400.toml), `--maps N`
//! (default 8), `--lucks K` (histories of misfortune on each map, default 1),
//! `--years N` (default 30), `--first-map N` (default 1): the maps kept back, 101
//! to 116, are for one look before a pack changes (docs/tuning_rubric.md).
//!
//! Gate M, over centuries: `--at 1450,1600,1750` compares at each of those
//! years within one run of each world, and `--base-layer FILE`, which can be
//! given more than once, lays a trial under both sides.
//!
//! Each world's figures are kept in target/partial for two weeks. A run cut short
//! takes up from there, and so does another whose settings, map and years are the
//! same on one side: where a trial lies on what the last one tried, only its own
//! side is new. The engine, this program and how they were compiled must be the
//! same too, by the mark of `crates/core/build.rs`; the documents may differ.
//!
//! Where a region has history's own figures for its part of the world, each date
//! ends with how far ours lie outside them (D-102).

use sim_core::{Config, World};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// The figures are averaged over this many last years, so that no single day,
/// season or plague decides them.
const WINDOW: u64 = 5;

const FIGURES: [(&str, &str); 30] = [
    ("people, times day 0", ""),
    ("food needs met", "%"),
    ("other needs met", "%"),
    ("hungry towns a year", ""),
    ("first towns deserted", "%"),
    ("people in the country", "%"),
    ("largest town over the median", "x"),
    ("grain price, dearest over cheapest month", "x"),
    ("coin inequality (Gini)", ""),
    ("poorest tenth of towns, food", "%"),
    ("cloth wanted that was had", "%"),
    ("tools wanted that were had", "%"),
    ("hold filled, loaded traders on the way", "%"),
    ("other needs by value, food left out", "%"),
    ("coin Gini among households", ""),
    ("work: the land, woods and sea", "%"),
    ("work: industry, mining, building", "%"),
    ("work: services and carrying", "%"),
    ("born a year per 1,000", ""),
    ("died of hunger a year per 1,000", ""),
    ("died of sickness and calamity per 1,000", ""),
    ("died otherwise a year per 1,000", ""),
    ("people in towns of 5,000 and more", "%"),
    ("largest town, thousands", ""),
    ("largest town, share of all people", "%"),
    ("grain price between towns, p90 over p10", "x"),
    ("in towns of 5,000, villages told apart", "%"),
    ("price over usual, goods only from abroad", "x"),
    ("price over usual, what homes buy made here", "x"),
    // Plague comes in waves, which the last years alone mostly miss.
    ("sickness, calamity, all years since last", ""),
];

/// Land work that is not farming, herding, hunting or fishing.
type Figures = [f64; FIGURES.len()];

/// The figures at the end of each of these many years, in rising order.
fn run(config: Config, checkpoints: &[u64]) -> Vec<Figures> {
    // A town no larger than the pack's smallest rank counts as country.
    let village = config.map.ranks.iter().map(|r| r.population[1]).min().unwrap_or(2000);
    let mut w = World::new(config);
    w.headless = true;
    let here: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).collect();
    let start: f64 = here.iter().map(|&s| f64::from(w.settlements[s].population)).sum();
    let mut gone = 0;
    let mut all = Vec::with_capacity(checkpoints.len());
    // Thousands of years lived since the last of these dates, and who had died of
    // sickness and calamity by then.
    let (mut lived, mut sick) = (0.0, lives(&w)[2]);
    for &years in checkpoints {
        let from = (365 * years.saturating_sub(WINDOW)).max(gone);
        while gone < from {
            live_a_day(&mut w, &mut lived);
            gone += 1;
        }
        let mut figures = look(&mut w, &here, start, village, from, 365 * years, &mut lived);
        let by_now = lives(&w)[2];
        figures[FIGURES.len() - 1] = (by_now - std::mem::replace(&mut sick, by_now)) / std::mem::take(&mut lived).max(1e-9);
        all.push(figures);
        gone = 365 * years;
    }
    all
}

/// A day, with the thousands of years lived in it added up.
fn live_a_day(w: &mut World, lived: &mut f64) {
    w.step();
    *lived += w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| f64::from(t.population)).sum::<f64>() / 365_000.0;
}

/// Born, died of hunger, of sickness and calamity, and otherwise, since the start.
/// Everyone counts, in towns founded or left since too.
fn lives(w: &World) -> [f64; 4] {
    w.settlements.iter().fold([0.0; 4], |a, t| [a[0] + f64::from(t.born), a[1] + t.deaths_by[0], a[2] + t.deaths_by[1], a[3] + t.deaths_by[2]])
}

/// Steps from one day to another and takes the figures over them.
fn look(w: &mut World, here: &[usize], start: f64, village: u32, from: u64, until: u64, alive: &mut f64) -> Figures {
    let grain = w.config.good_index("grain");
    let (mut people, mut fed, mut other, mut hungry, mut gini, mut tail, mut samples) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let mut prices = vec![Vec::new(); WINDOW as usize];
    // What was wanted and gone without of cloth and tools, as the window opens.
    let shortfall = |w: &World, name: &str| {
        w.config.good_index(name).map_or((0.0, 0.0), |g| (w.totals.wanted_goods[g], w.totals.short_no_coin[g] + w.totals.short_no_stock[g]))
    };
    let before = [shortfall(w, "cloth"), shortfall(w, "tools")];
    let (mut filled, mut loaded, mut households) = (0.0, 0.0, 0.0);
    // Wanted and gone without of every everyday good that is not food, at usual
    // prices.
    let basket = |w: &World| {
        let everyday = |g: usize| w.config.tiers.iter().any(|t| t.goods.contains_key(&w.config.goods[g].name));
        (0..w.config.goods.len()).filter(|&g| w.config.goods[g].food == 0.0 && everyday(g)).fold((0.0, 0.0), |(wanted, short), g| {
            let price = w.config.goods[g].base_price;
            (wanted + price * w.totals.wanted_goods[g], short + price * (w.totals.short_no_coin[g] + w.totals.short_no_stock[g]))
        })
    };
    let basket_before = basket(w);
    let lives_before = lives(w);
    let mut work = [0.0; 3];
    let head = w.config.scale.as_ref().map_or(100.0, |x| x.people_per_head);
    let mut places = [0.0; 6];
    let (mut spread, mut spreads) = (0.0, 0.0);
    // What households buy: what can only be had from abroad, and what is made here.
    let bought = |g: usize| w.config.goods[g].food > 0.0 || w.config.tiers.iter().any(|t| t.goods.contains_key(&w.config.goods[g].name));
    let made = |g: usize| w.config.recipes.iter().any(|r| r.output == w.config.goods[g].name);
    let sold_abroad = |g: usize| w.config.outside.iter().any(|o| o.goods.contains_key(&w.config.goods[g].name));
    let (here_made, from_abroad): (Vec<usize>, Vec<usize>) = (0..w.config.goods.len()).filter(|&g| bought(g) && (made(g) || sold_abroad(g))).partition(|&g| made(g));
    let mut dear = [0.0; 2];
    for day in from + 1..=until {
        live_a_day(w, alive);
        if day % 30 != 0 {
            continue;
        }
        let snap = w.snapshot();
        people += snap.world.people;
        fed += snap.world.fed();
        other += snap.world.supplied();
        hungry += f64::from(snap.world.hungry_towns);
        gini += w.coin_gini();
        let mut towns: Vec<f64> = here.iter().filter(|&&s| w.settlements[s].population > 0).map(|&s| w.settlements[s].fed).collect();
        towns.sort_by(f64::total_cmp);
        let worst = towns.len().div_ceil(10);
        tail += towns.iter().take(worst).sum::<f64>() / worst.max(1) as f64;
        samples += 1.0;
        let p = w.places_of_people(village);
        let p = [100.0 * p.country, p.largest_to_median, 100.0 * p.urban, p.largest / 1000.0, 100.0 * p.largest / (head * snap.world.people).max(1.0), 100.0 * w.in_opening_towns()];
        places.iter_mut().zip(p).for_each(|(a, b)| *a += b);
        households += w.household_coin_gini();
        work.iter_mut().zip(w.hands_by_work()).for_each(|(a, b)| *a += b);
        for t in w.traders.iter().filter(|t| !t.retired && matches!(t.place, sim_core::Place::Road { .. })) {
            let held: f64 = t.shown().map(|(g, amount, _)| amount * w.config.goods[g].bulk).sum::<f64>() + t.freight_bulk();
            if held > 0.0 {
                filled += held / w.config.transports[t.mode].capacity;
                loaded += 1.0;
            }
        }
        // The middle one of the goods, each at its mean over the towns.
        for (sum, list) in dear.iter_mut().zip([&from_abroad, &here_made]) {
            let mut times: Vec<f64> = list
                .iter()
                .map(|&g| {
                    let prices: Vec<f64> = here.iter().filter(|&&s| w.settlements[s].population > 0).map(|&s| w.price(s, g)).collect();
                    prices.iter().sum::<f64>() / prices.len().max(1) as f64 / w.config.goods[g].base_price
                })
                .collect();
            times.sort_by(f64::total_cmp);
            if !times.is_empty() {
                *sum += (times[(times.len() - 1) / 2] + times[times.len() / 2]) / 2.0;
            }
        }
        if let Some(g) = grain {
            let [low, _, high] = w.price_tenths(g);
            if low > 0.0 {
                spread += high / low;
                spreads += 1.0;
            }
            let (value, mouths) = w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none()).fold((0.0, 0.0), |(v, n), (s, t)| {
                let heads = f64::from(t.population);
                (v + heads * w.price(s, g), n + heads)
            });
            let year = ((day - from - 1) / 365) as usize;
            prices[year.min(WINDOW as usize - 1)].push(value / mouths.max(1.0));
        }
    }
    // Nothing where a pack has no such good.
    let had = |a: (f64, f64), b: (f64, f64)| if b.0 > a.0 { 100.0 * (1.0 - (b.1 - a.1) / (b.0 - a.0)) } else { 0.0 };
    let swings: Vec<f64> = prices
        .iter()
        .filter(|y| !y.is_empty())
        .map(|y| y.iter().copied().fold(0.0, f64::max) / y.iter().copied().fold(f64::MAX, f64::min))
        .collect();
    let hands = work.iter().sum::<f64>().max(1.0) / 100.0;
    let person_years = (people / samples).max(1.0) * (until - from) as f64 / 365.0 / 1000.0;
    let (lived, then) = (lives(w), lives_before);
    let rate = |k: usize| (lived[k] - then[k]) / person_years;
    [
        people / samples / start,
        100.0 * fed / samples,
        100.0 * other / samples,
        hungry / samples,
        100.0 * here.iter().filter(|&&s| w.settlements[s].population == 0).count() as f64 / here.len() as f64,
        places[0] / samples,
        places[1] / samples,
        swings.iter().sum::<f64>() / swings.len().max(1) as f64,
        gini / samples,
        100.0 * tail / samples,
        had(before[0], shortfall(w, "cloth")),
        had(before[1], shortfall(w, "tools")),
        100.0 * filled / f64::max(loaded, 1.0),
        had(basket_before, basket(w)),
        households / samples,
        work[0] / hands,
        work[1] / hands,
        work[2] / hands,
        rate(0),
        rate(1),
        rate(2),
        rate(3),
        places[2] / samples,
        places[3] / samples,
        places[4] / samples,
        spread / f64::max(spreads, 1.0),
        places[5] / samples,
        dear[0] / samples,
        dear[1] / samples,
        // The caller's, over more years than these.
        0.0,
    ]
}

/// One world's figures as kept on disk: the bits of each number, so that they come
/// back exactly. Nothing if there are none, or not as many as there should be.
fn kept(path: &PathBuf, checkpoints: usize) -> Option<Vec<Figures>> {
    let text = std::fs::read_to_string(path).ok()?;
    let all: Vec<f64> = text.split_whitespace().map(|x| u64::from_str_radix(x, 16).ok().map(f64::from_bits)).collect::<Option<_>>()?;
    (all.len() == checkpoints * FIGURES.len()).then(|| all.chunks(FIGURES.len()).map(|c| c.try_into().expect("a row of figures")).collect())
}

fn keep(path: &PathBuf, figures: &[Figures]) {
    let text: Vec<String> = figures.iter().flatten().map(|x| format!("{:x}", x.to_bits())).collect();
    // Whole or not at all.
    let part = path.with_extension("part");
    if std::fs::write(&part, text.join(" ")).and_then(|()| std::fs::rename(&part, path)).is_err() {
        eprintln!("cannot keep {}; a run cut short would start again", path.display());
    }
}

/// Drops the worlds this program kept over two weeks ago.
fn forget_old(partial: &PathBuf) {
    let old = |x: &std::fs::DirEntry| {
        let age = x.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        x.file_name().to_string_lossy().starts_with("world-") && age.is_some_and(|a| a.as_secs() > 14 * 24 * 3600)
    };
    for file in std::fs::read_dir(partial).into_iter().flatten().flatten().filter(old) {
        let _ = std::fs::remove_file(file.path());
    }
}

/// The mean and its standard error.
fn mean(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let spread = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    (mean, (spread / n).sqrt())
}

/// The figures here that are measured as history's own are, by their name there.
const AS_IN_HISTORY: [(&str, &str); 7] = [
    ("people", "people, times day 0"),
    ("towns", "people in towns of 5,000 and more"),
    ("capital", "largest town, share of all people"),
    ("land", "work: the land, woods and sea"),
    ("industry", "work: industry, mining, building"),
    ("services", "work: services and carrying"),
    ("births", "born a year per 1,000"),
];

/// In a world that opens in this year the towns of history are set against the
/// places that opened as towns (D-120). To be looked at again once new towns
/// should have grown out of villages (Q-101).
const TOWNS_BY_RANK: i64 = 1700;

/// Dates kept as a test of worlds that open in 1700 or later: looked at, and
/// never a reason to set a number (D-135).
const TEST_DATES: [i64; 2] = [1800, 1850];

/// Shown beside the distance from history, as it sees none of them (D-135).
const WITHIN: [(&str, &str); 4] = [
    ("coin Gini among households", "coin Gini"),
    ("price over usual, goods only from abroad", "goods from abroad at"),
    ("price over usual, what homes buy made here", "goods made here at"),
    ("died of hunger a year per 1,000", "dead of hunger"),
];

/// How far a figure lies outside its band, in percent of the band's middle.
fn off(value: f64, (low, high): (f64, f64)) -> f64 {
    200.0 * (low - value).max(value - high).max(0.0) / (low + high)
}

fn main() {
    let (mut pack, mut change, mut maps, mut lucks, mut years) = (String::from("packs/northern_1400.toml"), None, 8, 1, 30u64);
    let mut first = 1u64;
    let (mut under, mut at) = (Vec::new(), Vec::<i64>::new());
    // A whole pack to set against the first, in place of a change laid over it.
    let mut other = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().expect("this option needs a value");
        match arg.as_str() {
            "--pack" => pack = value(),
            "--to" => other = Some(value()),
            "--maps" => maps = value().parse().expect("a number"),
            "--first-map" => first = value().parse().expect("a number"),
            "--lucks" => lucks = value().parse().expect("a number"),
            "--years" => years = value().parse().expect("a number"),
            "--base-layer" => under.push(value()),
            "--at" => at = value().split(',').map(|y| y.trim().parse().expect("a year")).collect(),
            _ => change = Some(arg),
        }
    }
    let read = |path: &str| std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let base = read(&pack);
    let layers: Vec<String> = under.iter().map(|path| read(path)).collect();
    let layered = |over: Option<&str>| Config::parse_layers(&base, &layers.iter().map(String::as_str).chain(over).collect::<Vec<_>>());
    let mut arms = vec![layered(None).expect("the pack and what is laid over it")];
    if let Some(path) = &change {
        arms.push(layered(Some(&read(path))).expect("the change"));
    }
    if let Some(path) = &other {
        arms.push(Config::parse(&read(path)).expect("the other pack"));
    }
    let opens = arms[0].scenery.year;
    at.sort_unstable();
    at.dedup();
    let checkpoints: Vec<u64> = if at.is_empty() {
        vec![years]
    } else {
        at.iter().map(|&year| u64::try_from(year - opens).ok().filter(|&n| n > 0).expect("--at needs years after the pack opens")).collect()
    };
    assert!(checkpoints.windows(2).all(|p| p[1] - p[0] >= WINDOW), "--at needs years at least {WINDOW} apart");
    let jobs: Vec<(usize, u64, u64)> = (0..arms.len()).flat_map(|a| (first..first + maps).flat_map(move |m| (0..lucks).map(move |l| (a, m, l)))).collect();
    let next = AtomicUsize::new(0);
    let done = Mutex::new(vec![Vec::new(); jobs.len()]);
    // Another program, setting or set of years is another world. Why a value was
    // chosen makes no difference to it.
    let sides: Vec<u64> = arms
        .iter()
        .map(|config| {
            let plain = Config { notes: Default::default(), ..config.clone() };
            let mut hash = DefaultHasher::new();
            (env!("ENGINE_MARK"), format!("{plain:?}"), &checkpoints).hash(&mut hash);
            hash.finish()
        })
        .collect();
    let partial = PathBuf::from("target/partial");
    std::fs::create_dir_all(&partial).unwrap_or_else(|e| eprintln!("{}: {e}", partial.display()));
    forget_old(&partial);
    let resumed = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            scope.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::SeqCst);
                let Some(&(arm, map, luck)) = jobs.get(k) else { break };
                let mut config = arms[arm].clone();
                config.on_map(map, luck);
                let path = partial.join(format!("world-{:016x}-{map}-{luck}", sides[arm]));
                let figures = if let Some(figures) = kept(&path, checkpoints.len()) {
                    resumed.fetch_add(1, Ordering::SeqCst);
                    figures
                } else {
                    let figures = run(config, &checkpoints);
                    keep(&path, &figures);
                    figures
                };
                done.lock().unwrap()[k] = figures;
            });
        }
    });
    let done = done.into_inner().unwrap();
    if resumed.load(Ordering::SeqCst) > 0 {
        eprintln!("{} of {} worlds were run before by this engine, and are used again", resumed.load(Ordering::SeqCst), jobs.len());
    }
    let (runs, per_map) = ((maps * lucks) as usize, lucks as usize);
    if first != 1 {
        println!("maps {first} to {}", first + maps - 1);
    }
    for path in &under {
        println!("laid under both sides: {path}");
    }
    for (date, years) in checkpoints.iter().enumerate() {
        if date > 0 {
            println!();
        }
        println!("{pack}: {maps} maps, {lucks} histories each, {years} years (to {}), last {WINDOW} averaged", opens + *years as i64);
        for (f, (name, unit)) in FIGURES.iter().enumerate() {
            // A map's histories are averaged, as they are not maps of their own.
            let by_map = |arm: usize| -> Vec<f64> {
                done[arm * runs..(arm + 1) * runs].chunks(per_map).map(|c| c.iter().map(|r| r[date][f]).sum::<f64>() / per_map as f64).collect()
            };
            let first = by_map(0);
            let (m, se) = mean(&first);
            print!("{name:42} {m:8.2}{unit:1} ± {se:5.2}");
            if arms.len() > 1 {
                let second = by_map(1);
                let differences: Vec<f64> = second.iter().zip(&first).map(|(b, a)| b - a).collect();
                let (d, se) = mean(&differences);
                let up = differences.iter().filter(|&&x| x > 0.0).count();
                let down = differences.iter().filter(|&&x| x < 0.0).count();
                let verdict = if d.abs() > 2.0 * se { "" } else { "  (noise)" };
                print!("   with change {:+7.2} ± {se:5.2}, up on {up}, down on {down}{verdict}", d);
            }
            println!();
        }
        let history = sim_core::history::benchmarks().iter().filter_map(|b| {
            let name = AS_IN_HISTORY.iter().find(|x| x.0 == b.id)?.1;
            let name = if b.id == "towns" && opens == TOWNS_BY_RANK { "in towns of 5,000, villages told apart" } else { name };
            let band = sim_core::history::along(&b.sets.get(&arms[0].scenery.assets)?.bands, (opens + *years as i64) as f64)?;
            // What is told against the start is against that of this world.
            let base = b.base_for(&arms[0].scenery);
            let band = (band.0 / base, band.1 / base);
            let f = FIGURES.iter().position(|x| x.0 == name)?;
            let value = |arm: usize| mean(&done[arm * runs..(arm + 1) * runs].iter().map(|r| r[date][f]).collect::<Vec<_>>()).0;
            Some((b.id.as_str(), (0..arms.len()).map(|arm| off(value(arm), band)).collect::<Vec<_>>()))
        });
        let history: Vec<_> = history.collect();
        if !history.is_empty() {
            let side = |arm: usize| {
                let each: Vec<String> = history.iter().map(|(id, x)| format!("{id} {:.0}", x[arm])).collect();
                let all: Vec<f64> = history.iter().map(|(_, x)| x[arm]).collect();
                let root = (all.iter().map(|x| x * x).sum::<f64>() / all.len() as f64).sqrt();
                format!("{:.0}%, root mean square {root:.0}% ({})", mean(&all).0, each.join(", "))
            };
            println!("outside history's bands by {}", side(0));
            if arms.len() > 1 {
                println!("           with change by {}", side(1));
            }
            let within = |arm: usize| {
                let each: Vec<String> = WITHIN
                    .iter()
                    .map(|(name, short)| {
                        let f = FIGURES.iter().position(|x| x.0 == *name).expect("a figure of the list");
                        format!("{short} {:.2}{}", mean(&done[arm * runs..(arm + 1) * runs].iter().map(|r| r[date][f]).collect::<Vec<_>>()).0, FIGURES[f].1)
                    })
                    .collect();
                each.join(", ")
            };
            println!("not in that score: {}", within(0));
            if arms.len() > 1 {
                println!("      with change: {}", within(1));
            }
            if opens >= TOWNS_BY_RANK && TEST_DATES.contains(&(opens + *years as i64)) {
                println!("A TEST DATE: no number may be set by what stands here (D-135)");
            }
        }
        if lucks > 1 {
            // Which moves people more: the land, or what befalls it.
            let people: Vec<Vec<f64>> = done[..runs].chunks(per_map).map(|c| c.iter().map(|r: &Vec<Figures>| r[date][0]).collect()).collect();
            let between = mean(&people.iter().map(|m| mean(m).0).collect::<Vec<_>>());
            let within = people.iter().map(|m| mean(m).1 * (per_map as f64).sqrt()).sum::<f64>() / people.len() as f64;
            println!("spread of people between maps {:.3}, between histories on one map {within:.3}", between.1 * (maps as f64).sqrt());
        }
    }
}
