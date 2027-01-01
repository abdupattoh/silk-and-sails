//! Does coin lie idle in one place while a workshop that would pay goes
//! unbuilt in another? Asked before owners may build elsewhere (part 6 of
//! D-128 (The plan for 1700 to 1913)).
//!
//!     cargo run --release -p sim-core --example idle_coin -- MAP YEARS PACK [OVERLAY...]
//!
//! For each group of places, a mean of the reviews of each ten years: how many
//! have something that would pay, what it costs, what their owners can spend on
//! it, and how much of the cost they lack. `spare` is what owners hold above
//! what they keep back; they spend a quarter of it a month.

use sim_core::{Config, World};
use std::collections::BTreeMap;

fn main() {
    let mut args = std::env::args().skip(1);
    let map: u64 = args.next().unwrap().parse().unwrap();
    let years: u64 = args.next().unwrap().parse().unwrap();
    let files: Vec<String> = args.map(|f| std::fs::read_to_string(&f).unwrap()).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let mut config = Config::parse_layers(&files[0], &over).unwrap();
    config.on_map(map, 0);
    let most = config.investment.as_ref().unwrap().most_spent;
    let mut w = World::new(config);
    println!("{:<12}{:<14}{:>8}{:>10}{:>12}{:>12}{:>12}{:>10}", "years", "places", "number", "can build", "spare each", "cost each", "lacking", "days back");
    for ten in 0..years / 10 {
        let mut sums: BTreeMap<u8, [f64; 7]> = BTreeMap::new();
        let mut what: BTreeMap<String, f64> = BTreeMap::new();
        let mut reviews = 0.0;
        for day in 0..3650 {
            w.step();
            // The day before owners look round again, a quarter at a time.
            if day % 90 != 88 {
                continue;
            }
            reviews += 1.0;
            let largest = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).max_by_key(|&s| w.settlements[s].population).unwrap();
            for (s, t) in w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none() && t.population > 0) {
                let group = if s == largest { 0 } else if t.population >= 50 { 1 } else { 2 };
                let (spare, best) = w.could_build(s);
                let x = sums.entry(group).or_default();
                x[0] += 1.0;
                x[1] += spare;
                if let Some((days, name, cost)) = best {
                    let short = (cost - spare * most).max(0.0);
                    *x = [x[0], x[1], x[2] + 1.0, x[3] + cost, x[4] + short, x[5] + days, x[6]];
                    *what.entry(name).or_default() += short;
                }
            }
        }
        for (group, x) in &sums {
            let n = x[2].max(1e-9);
            println!("{:<12}{:<14}{:>8.0}{:>9.0}%{:>12.0}{:>12.0}{:>11.0}%{:>10.0}", format!("{}-{}", ten * 10, ten * 10 + 10), ["largest", "towns", "villages"][*group as usize], x[0] / reviews, 100.0 * x[2] / x[0], x[1] / x[0], x[3] / n, 100.0 * x[4] / x[3].max(1e-9), x[5] / n);
        }
        let mut what: Vec<_> = what.into_iter().collect();
        what.sort_by(|a, b| b.1.total_cmp(&a.1));
        println!("            lacking most: {}", what.iter().take(4).map(|(n, c)| format!("{n} {:.0}", c / reviews)).collect::<Vec<_>>().join(", "));
    }
}
