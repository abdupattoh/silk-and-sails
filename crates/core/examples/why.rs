//! Two questions from the 30-year measures (Q-041, Q-042): why so little of
//! what is short comes from over the sea, and why mines stand short of hands.
//!
//! Usage: cargo run --release -p sim-core --example why -- PACK [--seeds N] [--years N]

use sim_core::{Config, World};

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

fn main() {
    let (mut pack, mut seeds, mut years) = (String::new(), 4u64, 30u64);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--seeds" => seeds = args.next().and_then(|v| v.parse().ok()).expect("a number"),
            "--years" => years = args.next().and_then(|v| v.parse().ok()).expect("a number"),
            _ => pack = a,
        }
    }
    let config = Config::parse(&std::fs::read_to_string(&pack).expect("the pack")).expect("a pack");
    for seed in 1..=seeds {
        let mut c = config.clone();
        c.on_map(seed, 0);
        let mut w = World::new(c);
        for _ in 0..365 * years {
            w.step();
        }
        let home: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none() && w.settlements[s].population > 0).collect();
        let abroad: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_some()).collect();
        println!("\n== seed {seed}");
        let carriers: Vec<String> = w
            .config
            .transports
            .iter()
            .enumerate()
            .map(|(m, t)| format!("{} {}", t.name, w.traders.iter().filter(|x| !x.retired && x.mode == m).count()))
            .collect();
        println!("carriers: {}", carriers.join(", "));
        for &s in &abroad {
            println!("abroad {}: money level {:.2}", w.settlements[s].name, w.money_level(s));
        }
        for name in ["salt", "salted fish"] {
            let Some(g) = w.config.good_index(name) else { continue };
            let base = w.config.goods[g].base_price;
            let of = |harbour: bool| median(home.iter().filter(|&&s| w.settlements[s].harbour == harbour).map(|&s| w.price(s, g) / base).collect());
            let sea: Vec<String> = abroad.iter().filter(|&&s| w.settlements[s].stock[g] > 0.5).map(|&s| format!("{} {:.2}", w.settlements[s].name, w.price(s, g) / base)).collect();
            println!("{name}: price over usual, ports {:.2}, inland {:.2}, abroad {}", of(true), of(false), sea.join(", "));
        }
        let (Some(ore), Some(mine)) = (w.config.good_index("iron ore"), w.config.recipes.iter().position(|r| r.name == "iron mine")) else { continue };
        let need = w.config.recipes[mine].kit.as_ref().map_or(0.0, |k| k.need);
        let (mut price, mut used, mut tools, mut pay, mut hands) = (Vec::new(), 0, Vec::new(), Vec::new(), 0.0);
        for &s in &home {
            let town = &w.settlements[s];
            let Some(k) = town.sites.iter().position(|x| x.recipe == mine) else { continue };
            price.push(w.price(s, ore) / w.config.goods[ore].base_price);
            used += usize::from(town.used[ore]);
            let at_work = w.workers(s, k);
            hands += at_work;
            if need > 0.0 && at_work > 0.0 {
                tools.push((town.sites[k].kit / (at_work * need)).min(1.0));
            }
            let trades = &town.groups[..town.sites.len()];
            let people: f64 = trades.iter().map(|g| g.people).sum();
            let usual = trades.iter().map(|g| g.earns * g.people).sum::<f64>() / people.max(1e-9);
            pay.push(town.groups[k].earns / usual.max(1e-9));
        }
        let held = if tools.is_empty() { "no tool kit".to_string() } else { format!("{:.0}% of tools held", 100.0 * mean(&tools)) };
        println!(
            "iron mines: {} towns, {used} use ore themselves, ore price {:.2} of usual (median), {hands:.0} hands, {held}, pay {:.2} of the town's trades",
            price.len(),
            median(price),
            mean(&pay)
        );
    }
}
