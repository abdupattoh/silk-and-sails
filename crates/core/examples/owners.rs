//! Follows the owners of every town over the last years of a run: what they
//! take, what they hold, and how the town's market stands on the days they go
//! hungry.
//!
//!     cargo run --release -p sim-core --example owners -- PACK [OVERLAY...] [--years 150] [--window 20] [--seeds 2]

use sim_core::config::Config;
use sim_core::World;

/// Sums over the days looked at, for one town.
#[derive(Clone, Default)]
struct Town {
    name: String,
    days: f64,
    people: f64,
    fed: f64,
    rest_fed: f64,
    takings: f64,
    purse: f64,
    rest_purse: f64,
    /// The market's coin over its float.
    balance: f64,
    in_debt: f64,
    hungry: f64,
    hungry_in_debt: f64,
}

fn follow(config: Config, days: u64, window: u64) -> Vec<Town> {
    let mut w = World::new(config);
    (0..days - window).for_each(|_| w.step());
    let mut towns: Vec<Town> = Vec::new();
    for _ in 0..window {
        w.step();
        towns.resize(w.settlements.len().max(towns.len()), Town::default());
        for (s, town) in w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none() && t.population > 0) {
            let Some(k) = w.owners(s) else { continue };
            let meal = (0..w.config.goods.len())
                .filter(|&g| w.config.goods[g].food > 0.0 && town.stock[g] > 1e-6)
                .map(|g| w.price(s, g) / w.config.goods[g].food)
                .fold(f64::INFINITY, f64::min);
            if !meal.is_finite() {
                continue;
            }
            let own = &town.groups[k];
            let rest = |f: &dyn Fn(&sim_core::Group) -> f64| {
                let others = || town.groups.iter().enumerate().filter(|g| g.0 != k).map(|g| g.1);
                others().map(|g| f(g) * g.people).sum::<f64>() / others().map(|g| g.people).sum::<f64>().max(1e-9)
            };
            let (debt, hungry) = (town.market_cash < town.market_float, own.fed < 0.95);
            let t = &mut towns[s];
            t.name.clone_from(&town.name);
            t.days += 1.0;
            t.people += f64::from(town.population);
            t.fed += own.fed;
            t.rest_fed += rest(&|g| g.fed);
            t.takings += own.earns / meal;
            t.purse += own.purse / own.people.max(1e-9) / meal;
            t.rest_purse += rest(&|g| g.purse / g.people.max(1e-9)) / meal;
            t.balance += town.market_cash / town.market_float.max(1e-9);
            t.in_debt += f64::from(u8::from(debt));
            t.hungry += f64::from(u8::from(hungry));
            t.hungry_in_debt += f64::from(u8::from(hungry && debt));
        }
    }
    towns.retain(|t| t.days > 0.0);
    towns
}

fn main() {
    let (mut files, mut seeds, mut years, mut window) = (Vec::new(), 2u64, 150u64, 20u64);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut next = || args.next().and_then(|v| v.parse().ok()).expect("a number after the option");
        match arg.as_str() {
            "--seeds" => seeds = next(),
            "--years" => years = next(),
            "--window" => window = next(),
            _ => files.push(std::fs::read_to_string(&arg).unwrap_or_else(|e| panic!("{arg}: {e}"))),
        }
    }
    let layers: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let config = Config::parse_layers(&files[0], &layers).expect("the pack and what is laid over it");
    let worlds: Vec<Vec<Town>> = std::thread::scope(|scope| {
        let runs: Vec<_> = (1..=seeds)
            .map(|seed| {
                let mut config = config.clone();
                config.on_map(seed, 0);
                scope.spawn(move || follow(config, years * 365, window * 365))
            })
            .collect();
        runs.into_iter().map(|r| r.join().expect("a world")).collect()
    });
    let all: Vec<&Town> = worlds.iter().flatten().collect();
    let sum = |f: &dyn Fn(&Town) -> f64| all.iter().map(|t| f(t)).sum::<f64>();
    let hungry = sum(&|t| t.hungry).max(1.0);
    println!("days owners' food was under 95%: {:.1}% of town-days", 100.0 * hungry / sum(&|t| t.days).max(1.0));
    println!("market short of its float: {:.0}% of all town-days, {:.0}% of those hungry ones", 100.0 * sum(&|t| t.in_debt) / sum(&|t| t.days).max(1.0), 100.0 * sum(&|t| t.hungry_in_debt) / hungry);
    for (k, towns) in worlds.iter().enumerate() {
        println!("\nworld {}: towns by meals their owners missed. Takings and purses are a head, in days of food", k + 1);
        println!("{:<16} {:>6} {:>6} {:>9} {:>8} {:>7} {:>10} {:>9} {:>8}", "town", "people", "fed%", "others'%", "takings", "purse", "others'", "in debt%", "balance");
        let mut order: Vec<&Town> = towns.iter().collect();
        let missed = |t: &Town| (t.days - t.fed) * t.people / t.days;
        order.sort_by(|a, b| missed(b).total_cmp(&missed(a)));
        for t in order.iter().take(8) {
            let d = t.days;
            println!(
                "{:<16} {:>6.0} {:>6.1} {:>9.1} {:>8.2} {:>7.1} {:>10.1} {:>9.0} {:>8.2}",
                t.name, t.people / d, 100.0 * t.fed / d, 100.0 * t.rest_fed / d, t.takings / d, t.purse / d, t.rest_purse / d, 100.0 * t.in_debt / d, t.balance / d
            );
        }
    }
}
