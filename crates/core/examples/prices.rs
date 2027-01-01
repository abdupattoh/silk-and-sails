//! Why goods cost what they do: each price is the usual one, times how scarce
//! the good is, times what the place has of coin against its opening (Q-110).
//!
//!     cargo run --release -p sim-core --example prices -- PACK [OVERLAY...]
//!
//! Map 1, after 0, 2 and 7 years. Then who bought what in the seventh year,
//! and what kept the rest from it. Means over places, weighted by people; `stock` is
//! over what the market aims to hold, `met` what is used over what is wanted.

use sim_core::{Config, World};

fn main() {
    let files: Vec<String> = std::env::args().skip(1).map(|f| std::fs::read_to_string(&f).unwrap()).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let mut config = Config::parse_layers(&files[0], &over).unwrap();
    config.on_map(1, 0);
    let mut w = World::new(config);
    for year in 0..=7 {
        if [0, 2, 7].contains(&year) {
            let home: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none() && w.settlements[s].population > 0).collect();
            let people: f64 = home.iter().map(|&s| f64::from(w.settlements[s].population)).sum();
            let mean = |f: &dyn Fn(usize) -> f64| home.iter().map(|&s| f(s) * f64::from(w.settlements[s].population)).sum::<f64>() / people;
            println!("year {year}: coin of a place against its opening {:.2}", mean(&|s| w.money_level(s)));
            for (g, good) in w.config.goods.iter().enumerate() {
                let price = mean(&|s| w.price(s, g) / good.base_price);
                let stock = |s: usize| w.settlements[s].stock[g] / w.settlements[s].target[g].max(1e-9);
                let over = home.iter().filter(|&&s| stock(s) > 1.5).count();
                println!("  {:<20} price {:.2} of usual, stock {:>6.2} of aim, over 1.5 times in {over} of {} places", good.name, price, mean(&stock), home.len());
            }
        }
        if year > 0 && [2, 7].contains(&year) {
            // What comes only from abroad: what lies there, and where it has got to.
            for (g, good) in w.config.goods.iter().enumerate().filter(|(_, x)| x.name == "wine and groceries" || x.name == "linen and silk") {
                for (s, t) in w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_some() && t.used[g]) {
                    println!("  {} at {}: stock {:.0} of {:.0}, price {:.0}, its coin {:.0} of {:.0}", good.name, t.name, t.stock[g], t.target[g], w.price(s, g), t.market_cash, t.market_float);
                }
                let (mut carried, mut ships) = (0.0, 0);
                for t in &w.traders {
                    let n = t.cargo.iter().filter(|c| c.0 == g).map(|c| c.1).sum::<f64>();
                    carried += n;
                    ships += u32::from(n > 0.0);
                }
                println!("  {}: {carried:.0} with {ships} of {} carriers", good.name, w.traders.len());
                for (name, harbour) in [("harbours", true), ("inland", false)] {
                    let here: Vec<_> = w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none() && t.population > 0 && t.harbour == harbour).collect();
                    let n: f64 = here.iter().map(|(_, t)| f64::from(t.population)).sum();
                    let price = here.iter().map(|(s, t)| w.price(*s, g) * f64::from(t.population)).sum::<f64>() / n;
                    println!("  {} in {} {name}: price {price:.0}, stock {:.0}, in warehouses {:.0}", good.name, here.len(), here.iter().map(|(_, t)| t.stock[g]).sum::<f64>(), here.iter().map(|(_, t)| t.merchants.stock.get(g).copied().unwrap_or(0.0)).sum::<f64>());
                }
            }
        }
        let before = w.totals.clone();
        (0..365).for_each(|_| w.step());
        if year == 6 {
            let (now, days) = (&w.totals, 365.0);
            println!("in year 7, a day: wanted, had %, short for want of coin %, for want of goods %, coin spent by workers, by owners");
            for (g, good) in w.config.goods.iter().enumerate() {
                let wanted = now.wanted_goods[g] - before.wanted_goods[g];
                let (coin, goods) = (now.short_no_coin[g] - before.short_no_coin[g], now.short_no_stock[g] - before.short_no_stock[g]);
                let spent = |k: usize| (now.spent[k][g] - before.spent[k][g]) / days;
                if wanted > 0.0 || spent(0) + spent(1) > 0.0 {
                    let of = |x: f64| 100.0 * x / wanted.max(1e-9);
                    println!("  {:<20} {:>7.1} {:>5.0} {:>5.0} {:>5.0} {:>8.0} {:>8.0}", good.name, wanted / days, of(wanted - coin - goods), of(coin), of(goods), spent(0), spent(1));
                }
            }
            println!("  services: {:.0} and {:.0}", (now.spent_services[0] - before.spent_services[0]) / days, (now.spent_services[1] - before.spent_services[1]) / days);
        }
    }
}
