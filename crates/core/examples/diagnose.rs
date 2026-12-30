//! Per good: what is wanted, made and had, why the rest was not, and what it
//! costs. Per workshop: what holds it back.
//!
//! Usage: cargo run --release -p sim-core --example diagnose -- PACK [OVERLAY...]
//! Options: `--seeds N` (4), `--years N` (30), `--window N` (5),
//! `--at 1600,1870` (calendar years to report at, the run going to the last).

use sim_core::config::Config;
use sim_core::World;

/// Days between looks.
const EVERY: u64 = 10;

/// Sums over one window of one world.
#[derive(Clone)]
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
}

fn totals(w: &World) -> [Vec<f64>; 4] {
    let t = &w.totals;
    [t.wanted_goods.clone(), t.made.clone(), t.short_no_coin.clone(), t.short_no_stock.clone()]
}

fn run(config: Config, at: &[i64], window: u64) -> Vec<Window> {
    let mut w = World::new(config);
    let year_days = w.config.seasons.year_days;
    let start = w.config.scenery.year;
    let (goods, recipes) = (w.config.goods.len(), w.config.recipes.len());
    let mut out = Vec::new();
    for &year in at {
        let end = (year - start).max(1) as u64 * year_days;
        let begin = end.saturating_sub(window * year_days).max(w.day);
        while w.day < begin {
            w.step();
        }
        let before = totals(&w);
        let mut sum = Window { year, people: 0.0, food: 0.0, other: 0.0, goods: vec![[0.0; 6]; goods], works: vec![[0.0; 6]; recipes] };
        let (mut looks, mut towns) = (0.0f64, 0.0f64);
        while w.day < end {
            w.step();
            if w.day % EVERY != 0 {
                continue;
            }
            looks += 1.0;
            for (s, town) in w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none() && t.population > 0) {
                let people = f64::from(town.population);
                towns += 1.0;
                sum.people += people;
                sum.food += town.fed * people;
                sum.other += town.supplied * people;
                for g in 0..goods {
                    sum.goods[g][4] += w.price(s, g) / w.config.goods[g].base_price;
                    if town.stock[g] < 0.5 {
                        sum.goods[g][5] += 1.0;
                    }
                }
                for (k, site) in town.sites.iter().enumerate() {
                    let r = &w.config.recipes[site.recipe];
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
        sum.food /= sum.people.max(1.0);
        sum.other /= sum.people.max(1.0);
        sum.people /= looks;
        out.push(sum);
    }
    out
}

fn main() {
    let (mut files, mut at, mut seeds, mut years, mut window) = (Vec::new(), Vec::new(), 4u64, 30i64, 5u64);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut next = || args.next().expect("a value after the option");
        match arg.as_str() {
            "--seeds" => seeds = next().parse().expect("a number"),
            "--years" => years = next().parse().expect("a number"),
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
    let runs: Vec<Vec<Window>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (1..=seeds)
            .map(|seed| {
                let (mut config, at) = (config.clone(), &at);
                config.seed = seed;
                scope.spawn(move || run(config, at, window))
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("a world")).collect()
    });
    let n = runs.len() as f64;
    for c in 0..at.len() {
        let mean = |f: &dyn Fn(&Window) -> f64| runs.iter().map(|r| f(&r[c])).sum::<f64>() / n;
        println!("\n=== {} ({seeds} worlds, last {window} years): {:.0} people, food {:.1}%, other needs {:.1}%", runs[0][c].year, mean(&|w| w.people), 100.0 * mean(&|w| w.food), 100.0 * mean(&|w| w.other));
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
    }
}
