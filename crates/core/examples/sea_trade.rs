//! Sea trade against what the pack says was really traded, good by good: units
//! a day out and in, the amount of the day, and the price at home and abroad,
//! with the coin in the country for each head of a hundred people.
//! For asking what holds trade back: too few ships, too little coin, or nobody
//! at home who wants the goods.
//!
//!     cargo run --release -p sim-core --example sea_trade -- YEARS EVERY PACK [OVERLAY...]
//!
//! Map 1. The price at home is that of the largest town, and the mean over the
//! people of other towns by the sea or a river, and of those inland.

use sim_core::{Config, World};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [years, every] = [0, 1].map(|i: usize| args[i].parse::<u64>().expect("years"));
    let files: Vec<String> = args[2..].iter().map(|f| std::fs::read_to_string(f).expect("a file")).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let mut c = Config::parse_layers(&files[0], &over).expect("a pack");
    c.on_map(1, 0);
    let goods = c.goods.len();
    let mut w = World::new(c);
    let mut before = vec![[0.0; 2]; goods];
    let mut left = 0.0;
    for year in 1..=years {
        for _ in 0..365 {
            w.step();
        }
        if year % every != 0 {
            continue;
        }
        let coin: Vec<String> = w.settlements.iter().filter(|t| t.outside.is_some()).map(|t| format!("{} {:.0}%", t.name, 100.0 * t.market_cash / t.market_float)).collect();
        let far: f64 = w.settlements.iter().filter(|t| t.outside.is_some()).map(|t| t.market_cash).sum();
        let people: f64 = w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| f64::from(t.population)).sum();
        println!("{}  {people:.0} heads with {:.0} coin each  {} ships  surplus leaving {:.0} coin a day  coin abroad: {}", w.year(), (w.total_money() - far) / people, w.traders.iter().filter(|t| !t.retired && w.config.transports[t.mode].cost.contains_key(&sim_core::map::Terrain::Sea)).count(), (w.totals.lent_abroad - left) / (365 * every) as f64, coin.join(", "));
        left = w.totals.lent_abroad;
        println!("   good                   out  asked     in  asked   first  ports inland  abroad  value a day, out and in");
        let mut all = [0.0; 4];
        for g in 0..goods {
            let now = [w.totals.exported[g], w.totals.imported[g] + w.totals.ordered_abroad[g]];
            let [out, back] = std::array::from_fn(|i| (now[i] - before[g][i]) / 365.0 / every as f64);
            before[g] = now;
            let name = &w.config.goods[g].name;
            let offers = || w.config.outside.iter().filter_map(|m| m.goods.get(name)).filter(|o| o.open_in(w.year()));
            let asked = |buys: bool| offers().filter(|o| (o.price >= 1.0) == buys).map(|o| o.a_day(w.year(), 1.0)).sum::<f64>();
            let (sell, buy) = (asked(true), asked(false));
            if sell + buy + out + back < 0.1 {
                continue;
            }
            let (mut home, mut far) = ([[0.0; 2]; 3], [0.0; 2]);
            let first = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none()).max_by_key(|&s| w.settlements[s].population);
            for (s, t) in w.settlements.iter().enumerate() {
                if t.outside.is_none() && t.population > 0 {
                    let n = f64::from(t.population);
                    let of = &mut home[if Some(s) == first { 0 } else if t.harbour { 1 } else { 2 }];
                    *of = [of[0] + w.price(s, g) * n, of[1] + n];
                } else if w.price(s, g) > 0.0 && offers().next().is_some() {
                    far = [far[0] + w.price(s, g), far[1] + 1.0];
                }
            }
            let mean = |x: [f64; 2]| x[0] / f64::max(x[1], 1.0);
            let ([city, ports, inland], abroad) = (home.map(mean), mean(far));
            println!("   {name:20} {out:6.1} {sell:6.1} {back:6.1} {buy:6.1} {city:7.1} {ports:6.1} {inland:6.1} {abroad:7.1} {:8.0} {:8.0}", out * abroad, back * abroad);
            for (k, x) in [out * abroad, sell * abroad, back * abroad, buy * abroad].into_iter().enumerate() {
                all[k] += x;
            }
        }
        println!("   in all, coin a day: out {:.0} of {:.0} asked, in {:.0} of {:.0}", all[0], all[1], all[2], all[3]);
    }
}
