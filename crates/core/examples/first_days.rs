//! How a world opens: what the largest town and the rest have in the first weeks.
//! Late figures beside them show where it settles.
//!
//! Usage: cargo run --release -p sim-core --example first_days -- PACK [OVERLAY...]

use sim_core::{Config, World};

fn main() {
    let files: Vec<String> = std::env::args().skip(1).map(|p| std::fs::read_to_string(p).expect("a file")).collect();
    let layers: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let mut w = World::new(Config::parse_layers(&files[0], &layers).expect("a pack"));
    let home: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none() && w.settlements[s].population > 0).collect();
    let big = *home.iter().max_by_key(|&&s| w.settlements[s].population).unwrap();
    let everyday: Vec<usize> = ["salt", "tools", "shoes", "clothes", "wine and groceries", "linen and silk"].iter().filter_map(|n| w.config.good_index(n)).collect();
    println!("day    largest: food other  coin a head  stock over aim, {}", everyday.iter().map(|&g| w.config.goods[g].name.as_str()).collect::<Vec<_>>().join(", "));
    for day in 0..=1080u64 {
        if [0, 1, 3, 7, 14, 30, 60, 90, 180, 360, 720, 1080].contains(&day) {
            let show = |towns: &[usize]| {
                let n: f64 = towns.iter().map(|&s| f64::from(w.settlements[s].population)).sum();
                let mean = |f: &dyn Fn(usize) -> f64| towns.iter().map(|&s| f(s) * f64::from(w.settlements[s].population)).sum::<f64>() / n;
                let stock: Vec<String> = everyday.iter().map(|&g| format!("{:.2}", towns.iter().map(|&s| w.settlements[s].stock[g]).sum::<f64>() / towns.iter().map(|&s| w.settlements[s].target[g]).sum::<f64>().max(1e-9))).collect();
                format!("{:3.0}% {:3.0}%  {:5.0}  {}", 100.0 * mean(&|s| w.settlements[s].fed), 100.0 * mean(&|s| w.settlements[s].supplied), mean(&|s| w.settlements[s].household_cash / f64::from(w.settlements[s].population)), stock.join(" "))
            };
            let rest: Vec<usize> = home.iter().copied().filter(|&s| s != big).collect();
            println!("{day:<5} {}   | rest: {}", show(&[big]), show(&rest));
        }
        w.step();
    }
}
