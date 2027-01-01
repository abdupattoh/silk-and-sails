//! Where the coin lies, and how long those who own could live on what they
//! hold (Q-110): every kind of holder, then owners and workers, in the largest
//! town and elsewhere.
//!
//!     cargo run --release -p sim-core --example owners -- PACK [OVERLAY...]
//!
//! Map 1, as it opens and after 2, 5 and 10 years. `days` is coin held over what a day brings.

use sim_core::{Config, World};

fn main() {
    let files: Vec<String> = std::env::args().skip(1).map(|f| std::fs::read_to_string(&f).unwrap()).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let mut config = Config::parse_layers(&files[0], &over).unwrap();
    config.on_map(1, 0);
    let mut w = World::new(config);
    println!("{:<6}{:>12}{:>34}{:>34}", "year", "all coin", "owners: % of coin, days", "workers: % of coin, days");
    for year in 0..=10 {
        if [0, 2, 5, 10].contains(&year) {
            let all = w.total_money();
            let home = || w.settlements.iter().filter(|t| t.outside.is_none());
            let abroad: f64 = w.settlements.iter().filter(|t| t.outside.is_some()).map(|t| t.market_cash + t.household_cash).sum();
            let sites: f64 = home().flat_map(|t| &t.sites).map(|x| x.cash).sum();
            let held = [
                ("households", home().map(|t| t.household_cash).sum()), ("workshops", sites), ("markets", home().map(|t| t.market_cash).sum()),
                ("warehouses", home().map(|t| t.merchants.cash).sum()), ("carriers", w.traders.iter().map(|t| t.cash).sum()),
                ("town chests", home().map(|t| t.treasury).sum()), ("lord and realm", w.lords.iter().map(|l| l.purse).sum::<f64>() + w.treasury), ("abroad", abroad),
            ];
            println!("{year:<6}{}", held.map(|(name, x): (&str, f64)| format!("{name} {:.1}%", 100.0 * x / all)).join("  "));
            let first = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).max_by_key(|&s| w.settlements[s].population).unwrap();
            // What draws people, pay over all who work times the chance of a place, and what is found there.
            let mut draw = [[0.0f64; 4]; 2];
            for (s, t) in w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none() && t.population > 0) {
                let x = &mut draw[usize::from(s != first)];
                let n = f64::from(t.population);
                let served = &t.groups[t.sites.len()..w.owners(s).unwrap_or(t.groups.len())];
                let (pay, heads) = served.iter().fold((0.0, 0.0), |a, g| (a.0 + g.earns * g.people, a.1 + g.people));
                *x = [x[0] + w.hope(s) * n, x[1] + n, x[2] + pay, x[3] + heads];
            }
            let show = |x: [f64; 4]| format!("hope {:.2}, services pay {:.2}", x[0] / x[1].max(1e-9), x[2] / x[3].max(1e-9));
            println!("{year:<6}first: {}; rest: {}", show(draw[0]), show(draw[1]));
            for (name, here) in [("first", true), ("rest", false)] {
                let mut sums = [[0.0f64; 3]; 2];
                for (s, t) in w.settlements.iter().enumerate().filter(|(s, t)| t.outside.is_none() && (*s == first) == here) {
                    for (k, g) in t.groups.iter().enumerate() {
                        let x = &mut sums[usize::from(w.owners(s) != Some(k))];
                        *x = [x[0] + g.purse, x[1] + g.earns * g.people, x[2] + g.people];
                    }
                }
                let show = |x: [f64; 3]| format!("{:>8.1}% {:>6.0} days {:>7.0} each", 100.0 * x[0] / all, x[0] / x[1].max(1e-9), x[0] / x[2].max(1e-9));
                println!("{:<6}{:>12.0}{:>34}{:>34}  {name}", year, all, show(sums[0]), show(sums[1]));
            }
        }
        (0..365).for_each(|_| w.step());
    }
}
