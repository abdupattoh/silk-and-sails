//! What each market abroad sells to the country and buys from it, a day, and
//! what that does to the country's coin and prices. For asking how England
//! traded overseas (Q-105, Q-107).
//!
//!     cargo run --release -p sim-core --example abroad -- [YEARS] PACK [OVERLAY...]
//!
//! Map 1, in the third and the seventh year, or those given, as 90,151,168.
//! Units a day, and behind a stroke the most the market would; `worth` is at the
//! market's price at the day's end; what rots in its store counts as sold.

use sim_core::{Config, World};

fn main() {
    let given: Option<Vec<usize>> = std::env::args().nth(1).and_then(|x| x.split(',').map(|y| y.parse().ok()).collect());
    let years = given.clone().unwrap_or_else(|| vec![3, 7]);
    let files: Vec<String> = std::env::args().skip(if given.is_some() { 2 } else { 1 }).map(|f| std::fs::read_to_string(&f).unwrap()).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let mut c = Config::parse_layers(&files[0], &over).unwrap();
    c.on_map(1, 0);
    let mut w = World::new(c);
    let goods = w.config.goods.len();
    let abroad: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_some()).collect();
    let people = |w: &World| f64::from(w.settlements.iter().map(|t| t.population).sum::<u32>());
    let first = people(&w);
    for year in 1..=years.iter().copied().max().unwrap_or(0) {
        if !years.contains(&year) {
            for _ in 0..365 {
                w.step();
            }
            continue;
        }
        let (coin, struck) = (w.total_money(), w.totals.minted);
        // In units, and in coin at the market's own price: out of the country, and in.
        let mut out = vec![vec![[0.0f64; 2]; goods]; abroad.len()];
        let mut into = out.clone();
        let mut most_a_day = vec![vec![0.0f64; goods]; abroad.len()];
        // Coin the market paid out, less what it took in.
        let mut paid = vec![0.0f64; abroad.len()];
        for _ in 0..365 {
            let before: Vec<Vec<f64>> = abroad.iter().map(|&s| w.settlements[s].stock.clone()).collect();
            let held: Vec<f64> = abroad.iter().map(|&s| w.settlements[s].market_cash).collect();
            let times = people(&w) / first;
            let now = w.year();
            w.step();
            for (i, &s) in abroad.iter().enumerate() {
                let market = &w.config.outside[w.settlements[s].outside.unwrap()];
                let opened = if market.settles { w.settlements[s].market_float } else { held[i] };
                paid[i] += (opened - w.settlements[s].market_cash) / 365.0;
                for g in 0..goods {
                    let Some(offer) = market.goods.get(&w.config.goods[g].name) else { continue };
                    if !offer.open_in(now) {
                        continue;
                    }
                    // The market makes or uses its share before any ship trades.
                    let most = offer.a_day(now, if market.scale_with_people { times } else { 1.0 });
                    most_a_day[i][g] += most / 365.0;
                    // One that only buys makes nothing (D-154).
                    let only_buys = w.config.market.abroad_sells_its_own && offer.price >= 1.0;
                    let own = if only_buys { -most.min(before[i][g]) } else { (w.settlements[s].target[g] - before[i][g]).clamp(-most, most) };
                    let landed = w.settlements[s].stock[g] - before[i][g] - own;
                    let sum = if landed > 0.0 { &mut out[i][g] } else { &mut into[i][g] };
                    sum[0] += landed.abs() / 365.0;
                    sum[1] += landed.abs() * w.price(s, g) / 365.0;
                }
            }
        }
        println!("year {year}: coin {:.0} to {:.0}, of it struck or come in from beyond {:.0}", coin, w.total_money(), w.totals.minted - struck);
        for (i, &s) in abroad.iter().enumerate() {
            let most = &most_a_day[i];
            let list = |sums: &[[f64; 2]]| -> String {
                let line: String = (0..goods).filter(|&g| sums[g][0] > 0.05).map(|g| format!(" {} {:.1}/{:.0}", w.config.goods[g].name, sums[g][0], most[g])).collect();
                format!("{line}, worth {:.0}", sums.iter().map(|x| x[1]).sum::<f64>())
            };
            println!("  {}: pays out {:.0} coin a day more than it takes\n      buys{}\n      sells{}", w.settlements[s].name, paid[i], list(&out[i]), list(&into[i]));
        }
        for name in ["grain", "meat and dairy", "wool", "cloth", "clothes", "timber", "tools"] {
            let Some(g) = w.config.good_index(name) else { continue };
            let here: Vec<f64> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).map(|s| w.price(s, g)).collect();
            print!("  {name} {:.1}/{:.0}", here.iter().sum::<f64>() / here.len() as f64, w.config.goods[g].base_price);
        }
        println!();
    }
}
