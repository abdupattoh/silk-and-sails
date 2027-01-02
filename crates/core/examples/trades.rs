//! Every trade of the country through one year: how many live by it, what it
//! pays them, and how busy its workshops are. For asking why hands stay where
//! they are (Q-104).
//!
//!     cargo run --release -p sim-core --example trades -- [YEAR] PACK [OVERLAY...]
//!
//! Map 1, the seventh year or the one given. `earns` is a head a day, what goes round the town left
//! out; `places` are the hands there is room for; `level` how busy, from 0 to 1.
//! Then the mean price of some goods over their usual one.

use sim_core::{Config, World};
fn main() {
    let given: Option<usize> = std::env::args().nth(1).and_then(|x| x.parse().ok());
    let files: Vec<String> = std::env::args().skip(if given.is_some() { 2 } else { 1 }).map(|f| std::fs::read_to_string(&f).unwrap()).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let mut c = Config::parse_layers(&files[0], &over).unwrap(); c.on_map(1, 0);
    let mut w = World::new(c);
    for _ in 0..365 * (given.unwrap_or(7).max(1) - 1) { w.step(); }
    let n = w.config.recipes.len(); let sv = w.config.services.len();
    let mut a = vec![[0.0f64; 7]; n + sv + 1];
    for d in 0..365 { w.step(); if d % 5 != 0 { continue; }
      for (s, t) in w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none() && t.population > 0) {
        for (k, g) in t.groups.iter().enumerate() {
          let r = t.sites.get(k).map_or_else(|| n + (k - t.sites.len()).min(sv), |x| x.recipe);
          let x = &mut a[r]; x[0] += g.people / 73.0; x[1] += g.people * g.earns / 73.0; x[2] += g.people * g.fed / 73.0;
          if let Some(site) = t.sites.get(k) { let pl = w.places(s, k); let wk = w.workers(s, k); x[3] += site.made / 73.0; x[4] += pl / 73.0; x[5] += wk / 73.0; x[6] += site.level * wk / 73.0; }
        } } }
    let tot: f64 = a.iter().map(|x| x[0]).sum();
    println!("{:<18}{:>8}{:>8}{:>7}{:>9}{:>9}{:>9}{:>7}{:>9}", "", "% people", "earns", "fed", "made", "places", "workers", "level", "made/wkr");
    for (r, x) in a.iter().enumerate().filter(|(_, x)| x[0] > 1.0) {
        let name = if r < n { w.config.recipes[r].name.clone() } else { w.config.services.get(r - n).map_or("owners".into(), |s| s.name.clone()) };
        println!("{:<18}{:>8.1}{:>8.2}{:>7.2}{:>9.0}{:>9.0}{:>9.0}{:>7.2}{:>9.2}", name, 100.0 * x[0] / tot, x[1] / x[0], x[2] / x[0], x[3], x[4], x[5], x[6] / x[5].max(1e-9), x[3] / x[5].max(1e-9));
    }
    for g in ["grain", "bread", "meat and dairy", "hides", "shoes", "clothes", "wool", "yarn", "cloth", "tools", "iron", "timber"] { let Some(g) = w.config.good_index(g) else { continue }; let p: Vec<f64> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).map(|s| w.price(s, g)).collect(); print!("{} {:.1}/{:.0}  ", w.config.goods[g].name, p.iter().sum::<f64>() / p.len() as f64, w.config.goods[g].base_price); }
    println!();
}
