//! A quick gate before a long scorecard: a few seeds for a few years, stopping
//! at the first day the books stop adding up.
//!
//! Usage: cargo run --release -p sim-core --example canary -- [PACK] [OVERLAY]
//! Options: `--seeds N` (8), `--years N` (5).

use sim_core::config::Config;
use sim_core::World;

/// Days between the checks.
const EVERY: u64 = 10;

fn broken(w: &World, money: f64) -> Option<String> {
    let drift = w.total_money() - w.totals.minted - money;
    if !(drift.abs() <= 1e-2) {
        return Some(format!("coin drifted by {drift:.3}"));
    }
    for s in &w.settlements {
        if !s.household_cash.is_finite() || !s.market_cash.is_finite() {
            return Some(format!("coin in {} is not a number", s.name));
        }
        if s.stock.iter().any(|x| !(*x >= -1e-6 && x.is_finite())) {
            return Some(format!("bad stock in {}", s.name));
        }
        if let Some(x) = s.sites.iter().find(|x| !(x.cash >= -1e-6 && x.cash.is_finite())) {
            return Some(format!("the {} in {} owes {:.4} coins", w.config.recipes[x.recipe].name, s.name, -x.cash));
        }
        if let Some(g) = s.groups.iter().position(|g| !(g.purse >= -1e-6 && g.purse.is_finite())) {
            return Some(format!("group {g} of {} (of {} workshops) in {} owes {:.4} coins", s.groups.len(), s.sites.len(), s.name, -s.groups[g].purse));
        }
    }
    if w.lords.iter().any(|l| !(l.purse >= -1e-6 && l.purse.is_finite())) {
        return Some("a lord owes coin".into());
    }
    w.settlements.iter().all(|s| s.population == 0).then(|| "every town is deserted".to_string())
}

fn main() {
    let (mut files, mut seeds, mut years) = (Vec::new(), 8, 5);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut number = || args.next().and_then(|x| x.parse().ok()).expect("a number");
        match arg.as_str() {
            "--seeds" => seeds = number(),
            "--years" => years = number(),
            _ => files.push(std::fs::read_to_string(&arg).unwrap_or_else(|e| panic!("{arg}: {e}"))),
        }
    }
    if files.is_empty() {
        files.push(std::fs::read_to_string("packs/northern_1400.toml").expect("run from the repository root"));
    }
    let layers: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let config = Config::parse_layers(&files[0], &layers).expect("the pack and what is laid over it");
    let results: Vec<(u64, Option<(u64, String)>, f64, f64, usize)> = std::thread::scope(|scope| {
        let runs: Vec<_> = (1..=seeds)
            .map(|seed| {
                let mut config = config.clone();
                config.on_map(seed, 0);
                scope.spawn(move || {
                    let mut w = World::new(config);
                    let money = w.total_money() - w.totals.minted;
                    let days = years * w.config.seasons.year_days;
                    let (mut food, mut other, mut n) = (0.0, 0.0, 0.0);
                    let mut failed = None;
                    for day in 1..=days {
                        w.step();
                        if day % EVERY != 0 {
                            continue;
                        }
                        if let Some(why) = broken(&w, money) {
                            failed = Some((day, why));
                            break;
                        }
                        // The last two years tell the trend.
                        if day + 2 * w.config.seasons.year_days > days {
                            let now = w.snapshot().world;
                            (food, other, n) = (food + now.fed(), other + now.supplied(), n + 1.0);
                        }
                    }
                    let deserted = w.settlements.iter().filter(|s| s.outside.is_none() && s.population == 0).count();
                    (seed, failed, 100.0 * food / f64::max(n, 1.0), 100.0 * other / f64::max(n, 1.0), deserted)
                })
            })
            .collect();
        runs.into_iter().map(|r| r.join().expect("a run")).collect()
    });
    let mut failures = 0;
    for (seed, failed, food, other, deserted) in &results {
        let status = failed.as_ref().map_or("ok".to_string(), |(day, why)| format!("FAIL on day {day}: {why}"));
        failures += usize::from(failed.is_some());
        println!("seed {seed}: {status}; food {food:.1}%, other needs {other:.1}%, {deserted} deserted");
    }
    if failures > 0 {
        std::process::exit(1);
    }
}
