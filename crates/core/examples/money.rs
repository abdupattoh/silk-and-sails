//! Where the coin is, year by year.
//!
//!     cargo run --release -p sim-core --example money
//!     cargo run --release -p sim-core --example money -- change.toml

use sim_core::{Config, World};

fn show(w: &World, year: u64) {
    let home = || w.settlements.iter().filter(|t| t.outside.is_none());
    let households: f64 = home().map(|t| t.household_cash).sum();
    let owners: f64 = home().flat_map(|t| &t.groups).map(|g| g.purse).sum();
    let shops: f64 = home().flat_map(|t| &t.sites).map(|x| x.cash).sum();
    let markets: f64 = home().map(|t| t.market_cash.max(0.0)).sum();
    let debts: f64 = home().map(|t| t.market_cash.min(0.0)).sum();
    let abroad: f64 = w.settlements.iter().filter(|t| t.outside.is_some()).map(|t| t.market_cash).sum();
    let treasuries: f64 = home().map(|t| t.treasury).sum::<f64>() + w.treasury;
    let merchants: f64 = w.settlements.iter().map(|t| t.merchants.cash).sum();
    let traders: f64 = w.traders.iter().map(|t| t.cash).sum();
    let lords: f64 = w.lords.iter().map(|l| l.purse).sum();
    let total = w.total_money();
    let owed: f64 = home().flat_map(|t| &t.sites).map(|x| x.owed).sum();
    let floor = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none() && w.settlements[s].population > 0 && w.money_level(s) <= 0.26).count();
    let k = |x: f64| x / 1000.0;
    println!(
        "{year:4} {:7.0} {:8.0} {:7.0} {:7.0} {:8.0} {:8.0} {:7.0} {:7.0} {:7.0} {:7.0} {:7.0} {floor:5} {:8.0}",
        k(total), k(households), k(owners), k(shops), k(markets), k(debts), k(abroad), k(traders), k(lords), k(treasuries), k(merchants), k(owed)
    );
}

fn main() {
    let read = |p: &str| std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}"));
    let north = read("packs/northern_1400.toml");
    let change = std::env::args().nth(1).map(|p| read(&p));
    let trial = read("trials/real_1400.toml");
    let worlds = [("1400", north.clone()), ("1850", read("packs/steam_1850.toml")), ("real-scale trial", trial)];
    for (name, text) in worlds {
        // The trial is laid over the 1400 pack, and a change over that.
        let base = if name == "real-scale trial" { &north } else { &text };
        let layers: Vec<&str> = (name == "real-scale trial").then_some(text.as_str()).into_iter().chain(change.as_deref()).collect();
        let config = Config::parse_layers(base, &layers).expect("the pack");
        let mut w = World::new(config);
        println!("{name}, thousands of coins");
        println!("year   total  househ.  groups   shops  markets    debts  abroad traders   lords  treas. merchts floor     owed");
        for year in 0..=30 {
            if [0, 1, 5, 10, 20, 30].contains(&year) {
                show(&w, year);
            }
            for _ in 0..365 {
                w.step();
            }
        }
    }
}
