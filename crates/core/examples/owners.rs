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
    let mut before = [0.0f64; 3];
    let mut from = w.totals.owners_from;
    let mut goods: [Vec<f64>; 4] = std::array::from_fn(|_| vec![0.0; w.config.goods.len()]);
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
            let rest: Vec<f64> = (0..w.settlements.len()).filter(|&s| s != first && w.settlements[s].outside.is_none() && w.settlements[s].population > 0).map(|s| w.money_level(s)).collect();
            println!("{year:<6}prices for want or plenty of coin: {:.2} of usual in the largest town, {:.2} elsewhere", w.money_level(first), rest.iter().sum::<f64>() / rest.len().max(1) as f64);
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
            let t = &w.settlements[first];
            println!("{year:<6}the largest town: {} people of {}; so far born {}, died {}, came {}, went {}", t.population, w.settlements.iter().map(|t| t.population).sum::<u32>(), t.born, t.died, t.moved_in, t.moved_out);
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
        // A year of the owners, in coin a day: what came in by the books, and where it went.
        let (mut came, mut plenty, mut heads) = (0.0, 0.0, 0.0);
        let (mut at_most, mut ships, mut sums, mut taken) = (0.0f64, 0.0f64, [0.0f64; 2], 0.0);
        let sea = |w: &World, i: usize| !w.traders[i].retired && w.config.transports[w.traders[i].mode].quay;
        for day in 0..365 {
            let spent: Vec<f64> = w.traders.iter().map(|t| t.treats()).collect();
            w.step();
            for (s, t) in w.settlements.iter().enumerate() {
                let Some(k) = w.owners(s) else { continue };
                came += t.groups[k].earns * t.groups[k].people / 365.0;
                let usual: f64 = w.config.tiers.iter().find(|x| x.name == w.config.ownership.as_ref().unwrap().owners).unwrap().goods.iter().map(|(g, n)| n * w.price(s, w.config.good_index(g).unwrap())).sum();
                plenty += t.groups[k].purse / usual.max(1e-9) / 365.0;
                heads += t.groups[k].people / 365.0;
            }
            for i in (0..w.traders.len()).filter(|&i| sea(&w, i)) {
                taken += (w.traders[i].treats() - spent.get(i).copied().unwrap_or(0.0)).max(0.0) / 365.0;
                if day % 30 == 0 {
                    let (t, c) = (&w.traders[i], &w.config.traders);
                    let keeps = (2.0 * c.starting_cash).max(w.config.transports[t.mode].capacity * c.capital_per_load * 1.5);
                    let load: f64 = t.lots().map(|(_, n, paid)| n * paid).sum();
                    ships += 1.0;
                    at_most += f64::from(u8::from(t.cash + load >= 0.9 * keeps));
                    sums = [sums[0] + t.cash, sums[1] + load];
                }
            }
        }
        // Income by trade and place at the year's end, set out as Gregory King's table of 1688 is.
        let mut all: Vec<(f64, f64)> = w.settlements.iter().filter(|t| t.outside.is_none()).flat_map(|t| &t.groups).filter(|g| g.people > 0.0).map(|g| (g.earns, g.people)).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (heads_all, coin_all) = all.iter().fold((0.0, 0.0), |a, x| (a.0 + x.1, a.1 + x.0 * x.1));
        // The share of all income that goes to this part of the people, from the poorest up.
        let part = |upto: f64| {
            let mut left = upto * heads_all;
            all.iter().map(|&(pay, n)| { let k = n.min(left.max(0.0)); left -= k; pay * k }).sum::<f64>() / coin_all
        };
        let gini = 1.0 - (0..1000).map(|k| (part(k as f64 / 1000.0) + part((k + 1) as f64 / 1000.0)) / 1000.0).sum::<f64>();
        if [1, 4, 6, 9].contains(&year) {
            println!("{:<6}income, {:.2} coin a head a day: poorest 18% of people get {:.1}% of it, poorest 37% {:.1}%, richest 15% {:.1}%; Gini {gini:.2}", year + 1, coin_all / heads_all, 100.0 * part(0.18), 100.0 * part(0.37), 100.0 * (1.0 - part(0.85)));
        }
        let food = |g: usize| w.config.goods[g].food > 0.0;
        let now: f64 = (0..w.config.goods.len()).filter(|&g| food(g)).map(|g| w.totals.spent[1][g]).sum();
        let all: f64 = w.totals.spent[1].iter().sum();
        let sum = [now, all - now, w.totals.spent_services[1]];
        if [1, 4, 6, 9].contains(&year) {
            let [f, g, v]: [f64; 3] = std::array::from_fn(|k| (sum[k] - before[k]) / 365.0);
            println!("{:<6}owners, coin a day: {came:.0} comes in; food {f:.0}, goods {g:.0}, services {v:.0}; {heads:.0} heads, buying more once they hold {:.0} days' usual goods, and hold {:.0} for each", year + 1, w.config.people.comfort_plenty, plenty / heads);
            println!("{:<6}ships: {:.0}, each with {:.0} coin and a load that cost {:.0}; {:.0}% near or over what they may keep; {taken:.0} coin a day taken out for owners; coin lying where nobody lives abroad {:.0}", year + 1, ships / 13.0, sums[0] / ships.max(1.0), sums[1] / ships.max(1.0), 100.0 * at_most / ships.max(1.0), w.settlements.iter().filter(|t| t.outside.is_some()).map(|t| t.household_cash).sum::<f64>());
        }
        before = sum;
        // Each good: coin a day laid out by owners and by workers, as a share of what each earn, units bought of those wanted, and the price over the usual.
        if year == 9 {
            let (rich, poor) = (came, coin_all - came);
            let home: Vec<usize> = (0..w.settlements.len()).filter(|&s| w.settlements[s].outside.is_none() && w.settlements[s].population > 0).collect();
            println!("{:<6}{:<20}{:>9}{:>7}{:>10}{:>7}{:>9}{:>9}{:>9}", 10, "coin a day on", "owners", "%", "workers", "%", "bought", "wanted", "price");
            for (g, good) in w.config.goods.iter().enumerate() {
                let now = |k: usize| (w.totals.spent[k][g] - goods[k][g]) / 365.0;
                let price = home.iter().map(|&s| w.price(s, g) * f64::from(w.settlements[s].population)).sum::<f64>() / home.iter().map(|&s| f64::from(w.settlements[s].population)).sum::<f64>();
                if now(0) + now(1) > 1.0 {
                    println!("{:<6}{:<20}{:>9.0}{:>7.1}{:>10.0}{:>7.1}{:>9.1}{:>9.1}{:>9.2}", "", good.name, now(1), 100.0 * now(1) / rich, now(0), 100.0 * now(0) / poor, (w.totals.eaten[g] - goods[2][g]) / 365.0, (w.totals.wanted_goods[g] - goods[3][g]) / 365.0, price / good.base_price);
                }
            }
        }
        goods = [w.totals.spent[0].clone(), w.totals.spent[1].clone(), w.totals.eaten.clone(), w.totals.wanted_goods.clone()];
        if [1, 4, 6, 9].contains(&year) {
            let each: Vec<String> = sim_core::From::NAMES.iter().enumerate().map(|(k, name)| format!("{name} {:.0}", (w.totals.owners_from[k] - from[k]) / 365.0)).collect();
            println!("{:<6}owners' takings, coin a day: {}", year + 1, each.join(", "));
        }
        if [1, 4, 6, 9].contains(&year) {
            let each: Vec<String> = w.config.transports.iter().enumerate().map(|(m, t)| {
                let n = w.traders.iter().filter(|x| !x.retired && x.mode == m).count();
                format!("{n} {}s, {:.0} coin a day", t.name, n as f64 * t.cost_per_day)
            }).collect();
            let heads: f64 = w.settlements.iter().map(|t| f64::from(t.population)).sum();
            println!("{:<6}carriers and what they would cost on the road: {}; counted as {:.0} hands beside {:.0} people", year + 1, each.join(", "), w.hands_by_work()[2] - w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none()).map(|(s, _)| (0..w.config.services.len()).filter(|&i| w.config.services[i].houses.is_none()).map(|i| w.serving(s, i)).sum::<f64>()).sum::<f64>(), heads);
        }
        from = w.totals.owners_from;
    }
}
