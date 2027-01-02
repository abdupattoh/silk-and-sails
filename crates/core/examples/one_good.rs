//! One good through the years: made, sold abroad and bought there, its price
//! at home, who makes it and with what gear, against what the markets abroad
//! would take. For asking why a trade grows or does not.
//!
//!     cargo run --release -p sim-core --example one_good -- GOOD YEARS PACK [OVERLAY...]
//!
//! Map 1. A head is a hundred people, as its hands are a hundred workers.

use sim_core::{Config, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let files: Vec<String> = args[2..].iter().map(|f| std::fs::read_to_string(f).expect("a file")).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let mut c = Config::parse_layers(&files[0], &over).expect("a pack");
    c.on_map(1, 0);
    let g = c.good_index(&args[0]).expect("a good of the pack");
    let mut w = World::new(c);
    println!("year      made  abroad   asked  bought    price  towns  hands  places  gear  coin a hand");
    let mut before = [0.0; 3];
    for _ in 0..args[1].parse::<u64>().expect("years") {
        for _ in 0..365 {
            w.step();
        }
        let t = &w.totals;
        let now = [t.made[g] - t.made_abroad[g], t.exported[g], t.imported[g] + t.ordered_abroad[g]];
        let [made, sold, bought] = std::array::from_fn(|i| (now[i] - before[i]) / 365.0);
        before = now;
        let asked: f64 = w.config.outside.iter().filter_map(|m| m.goods.get(&args[0])).filter(|o| o.price >= 1.0 && o.open_in(w.year())).map(|o| o.a_day(w.year(), 1.0)).sum();
        let (mut towns, mut hands, mut places, mut gear, mut paid, mut price) = (0, 0.0, 0.0, 0.0, 0.0, 0.0);
        for (s, town) in w.settlements.iter().enumerate().filter(|t| t.1.outside.is_none() && t.1.population > 0) {
            let mut here = 0.0;
            for (k, site) in town.sites.iter().enumerate().filter(|x| w.config.recipes[x.1.recipe].output == args[0]) {
                let n = w.workers(s, k);
                here += n;
                places += w.places(s, k);
                gear += n * site.tech() as f64;
                paid += town.groups[k].people * town.groups[k].earns;
            }
            towns += usize::from(here > 0.5);
            price += here * w.price(s, g);
            hands += here;
        }
        let each = |x: f64| x / f64::max(hands, 1e-9);
        println!("{} {made:9.1} {sold:7.1} {asked:7.1} {bought:7.1} {:8.1} {towns:6} {hands:6.0} {places:7.0} {:5.2} {:8.1}", w.year(), each(price), each(gear), each(paid));
        if std::env::var("TOWNS").is_ok() {
            let raw = w.config.recipes.iter().find(|r| r.output == args[0]).and_then(|r| r.inputs.keys().next().cloned()).and_then(|n| w.config.good_index(&n)).unwrap();
            let mut rows: Vec<(f64, String)> = Vec::new();
            for (s, town) in w.settlements.iter().enumerate().filter(|t| t.1.outside.is_none() && t.1.population > 0) {
                for (k, site) in town.sites.iter().enumerate().filter(|x| w.config.recipes[x.1.recipe].output == args[0]) {
                    rows.push((site.made.max(w.workers(s, k) * 0.01), format!("   {:14} pop {:4} sea {:5} hands {:6.1} places {:5.1} made {:5.2} raw {:6.1} at {:5.1} goods {:6.1} at {:6.1} earns {:6.2} purse {:7.1} unemployed {:5.1} uses raw {:5.2} on its way {:5.1} merchants {:8.0} of stake {:6.0} holding {:5.1} all earn {:5.1}", town.name, town.population, town.harbour, w.workers(s, k), w.places(s, k), site.made, town.stock[raw], w.price(s, raw), town.stock[g], w.price(s, g), town.groups[k].earns, town.groups[k].purse, town.groups.last().unwrap().people, town.daily[raw], w.shipments.iter().filter(|x| x.to == s && x.good == raw).map(|x| x.amount).sum::<f64>(), town.merchants.cash, town.merchants.stake, town.merchants.stock.get(raw).copied().unwrap_or(0.0), town.groups.iter().map(|x| x.people * x.earns).sum::<f64>() / f64::from(town.population))));
                }
            }
            rows.sort_by(|a, b| b.0.total_cmp(&a.0));
            let abroad: Vec<String> = w.settlements.iter().enumerate().filter(|t| t.1.outside.is_some()).map(|(s, t)| format!("{} {:.0} held at {:.0}", t.name, t.stock[g], w.price(s, g))).collect();
            for (k, good) in w.config.goods.iter().enumerate() {
                let (out, back) = (w.totals.exported[k], w.totals.imported[k] + w.totals.ordered_abroad[k]);
                if out + back > 1.0 {
                    let abroad: Vec<String> = w.settlements.iter().enumerate().filter(|t| t.1.outside.is_some()).map(|(s, t)| format!("{:.0}/{:.0} at {:.0}", t.stock[k], t.target[k], w.price(s, k))).collect();
                    println!("      {:20} out {out:9.0} in {back:9.0} since the start; abroad {abroad:?}", good.name);
                }
            }
            println!("      coin abroad {:?}", w.settlements.iter().filter(|t| t.outside.is_some()).map(|t| (t.market_cash / t.market_float * 100.0).round()).collect::<Vec<_>>());
            let quays: f64 = w.settlements.iter().filter(|t| t.outside.is_none() && t.harbour).map(|t| t.stock[g]).sum();
            let inland: f64 = w.settlements.iter().filter(|t| t.outside.is_none() && !t.harbour).map(|t| t.stock[g]).sum();
            let store: f64 = w.settlements.iter().map(|t| t.merchants.stock.get(g).copied().unwrap_or(0.0)).sum();
            println!("   abroad: {abroad:?} quays {quays:.0} inland {inland:.0} warehouses {store:.0}");
            for (m, t) in w.config.transports.iter().enumerate() {
                let those: Vec<_> = w.traders.iter().filter(|x| x.mode == m).collect();
                let n = those.len().max(1) as f64;
                println!("   {:12} {:5} cash {:8.0} laden {:4} with it {:4} know a market abroad {:4}", t.name, those.len(), those.iter().map(|x| x.cash).sum::<f64>() / n, those.iter().filter(|x| x.cargo.is_some()).count(), those.iter().filter(|x| x.cargo.is_some_and(|c| c.0 == g)).count(), those.iter().filter(|x| x.known.iter().any(|k| w.settlements[k.0].outside.is_some())).count());
            }
            rows.iter().take(9).for_each(|r| println!("{}", r.1));
        }
    }
}
