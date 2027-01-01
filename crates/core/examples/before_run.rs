//! Faults that show in seconds, looked for before hours are spent on a run:
//! whether stores have room for what towns mean to keep in them, and whether
//! carriers have the coin to fill what they drive.
//!
//!     cargo run --release -p sim-core --example before_run -- 365 packs/northern_1400.toml \
//!         $(grep -v '#' trials/britain/bundle.txt) change.toml
//!
//! The days to live first, the pack, then what is laid over it. It says what is
//! so at the opening and after those days, on map 1, and judges nothing.

use sim_core::{Config, World};

fn median(mut all: Vec<f64>) -> f64 {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(0.0)
}

fn look(w: &World) {
    let towns: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none() && w.settlements[s].population > 0).collect();
    println!("\n{} days in, {} towns, {} carriers", w.day, towns.len(), w.carriers());

    println!("\nStores, by what a town means to keep and what it has, of the room there is");
    println!("  {:<14} {:>12} {:>14} {:>13} {:>12}", "", "meant, mid", "over its room", "room a head", "held, mid");
    let kinds: std::collections::BTreeSet<usize> = (0..w.config.goods.len()).map(|g| w.store_of(g)).collect();
    for k in kinds {
        let Some(store) = w.config.stores.get(k) else { continue };
        let goods: Vec<usize> = (0..w.config.goods.len()).filter(|&g| w.store_of(g) == k).collect();
        let share = |of: &dyn Fn(usize, usize) -> f64| -> Vec<f64> {
            let of_room = |&s: &usize| goods.iter().map(|&g| of(s, g) * w.config.goods[g].bulk).sum::<f64>() / w.settlements[s].space[k].max(1e-9);
            towns.iter().map(of_room).collect()
        };
        let meant = share(&|s, g| w.settlements[s].target[g]);
        let held = share(&|s, g| w.settlements[s].stock[g]);
        let over = meant.iter().filter(|&&x| x > 1.0).count();
        println!(
            "  {:<14} {:>11.0}% {:>7} of {:<4} {:>13} {:>11.0}%{}",
            store.name, 100.0 * median(meant), over, towns.len(), store.space_per_head, 100.0 * median(held),
            if 2 * over > towns.len() { "  <- no room for it in most" } else { "" }
        );
    }

    println!("\nCarriers, by the share of a full hold their coin buys at usual prices");
    let named = ["grain", "wool", "cloth"];
    println!("  {:<14} {:>8} {:>10} {:>10} {:>8} {:>8} {:>8}", "", "how many", "coin, mid", "hold", named[0], named[1], named[2]);
    for (m, vehicle) in w.config.transports.iter().enumerate() {
        // A load on the way is coin laid out.
        let coin: Vec<f64> = w.traders.iter().filter(|t| t.mode == m && !t.retired).map(|t| t.cash + t.lots().map(|(_, n, paid)| n * paid).sum::<f64>()).collect();
        if coin.is_empty() {
            continue;
        }
        let many = coin.len();
        let coin = median(coin);
        let fills = named.map(|name| {
            w.config.good_index(name).map_or("-".into(), |g| {
                let good = &w.config.goods[g];
                format!("{:.0}%", 100.0 * (coin / (good.base_price * vehicle.capacity / good.bulk)).min(1.0))
            })
        });
        println!("  {:<14} {many:>8} {coin:>10.0} {:>10.0} {:>8} {:>8} {:>8}", vehicle.name, vehicle.capacity, fills[0], fills[1], fills[2]);
    }
}

fn main() {
    let mut words = std::env::args().skip(1);
    let days: u32 = words.next().and_then(|d| d.parse().ok()).expect("days to live first, a pack, and what lies over it");
    let files: Vec<String> = words.map(|f| std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let mut config = Config::parse_layers(&files[0], &over).expect("a pack");
    config.on_map(1, 0);
    let mut w = World::new(config);
    w.headless = true;
    look(&w);
    if days > 0 {
        (0..days).for_each(|_| w.step());
        look(&w);
    }
}
