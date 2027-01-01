//! What people eat, food by food, what is made of each good and how many work at
//! it. For the plan of land and diet (D-083), to be held against England's figures.
//!
//! Usage: diet PACK [OVERLAY...] [--maps N] [--at 1420,1500]

use sim_core::{config::Config, World};

struct Seen {
    /// Per good: share of all meals eaten, units made a day, and its price at the
    /// dearest tenth of towns, the middle and the cheapest tenth, and % spoiled.
    goods: Vec<[f64; 6]>,
    /// Per recipe: share of all working hands.
    hands: Vec<f64>,
}

fn main() {
    let (mut files, mut maps, mut at) = (Vec::new(), 2u64, vec![1420i64]);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--maps" => maps = args.next().and_then(|x| x.parse().ok()).expect("a number"),
            "--at" => at = args.next().expect("years").split(',').map(|x| x.parse().expect("a year")).collect(),
            "--base-layer" => {}
            _ => files.push(std::fs::read_to_string(&a).unwrap_or_else(|e| panic!("{a}: {e}"))),
        }
    }
    let layers: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let pack = Config::parse_layers(&files[0], &layers).expect("the pack and its layers");
    let run = &|map: u64| {
        let mut c = pack.clone();
        c.on_map(c.seed + map, 0);
        let mut w = World::new(c);
        w.headless = true;
        let mut ends = Vec::new();
        for &year in &at {
            while w.year() < year - 5 {
                w.step();
            }
            let (eaten, made, spoiled, first) = (w.totals.eaten.clone(), w.totals.made.clone(), w.totals.spoiled.clone(), w.day);
            while w.year() < year {
                w.step();
            }
            let days = (w.day - first).max(1) as f64;
            let meals: Vec<f64> = (0..eaten.len()).map(|g| (w.totals.eaten[g] - eaten[g]) * w.config.goods[g].food).collect();
            let all: f64 = meals.iter().sum();
            let goods = (0..meals.len())
                .map(|g| {
                    let [low, mean, high] = w.price_tenths(g);
                    let new = w.totals.made[g] - made[g];
                    [100.0 * meals[g] / all.max(1e-9), new / days, low, mean, high, 100.0 * (w.totals.spoiled[g] - spoiled[g]) / new.max(1e-9)]
                })
                .collect();
            let mut hands = vec![0.0; w.config.recipes.len()];
            for t in w.settlements.iter().filter(|t| t.outside.is_none()) {
                t.sites.iter().zip(&t.groups).for_each(|(x, g)| hands[x.recipe] += g.people);
            }
            let sum: f64 = w.settlements.iter().filter(|t| t.outside.is_none()).flat_map(|t| &t.groups).map(|g| g.people).sum();
            hands.iter_mut().for_each(|h| *h *= 100.0 / sum.max(1e-9));
            ends.push(Seen { goods, hands });
        }
        ends
    };
    let worlds: Vec<Vec<Seen>> = std::thread::scope(|s| {
        let all: Vec<_> = (0..maps).map(|m| s.spawn(move || run(m))).collect();
        all.into_iter().map(|h| h.join().expect("a world")).collect()
    });
    println!("{maps} maps, mean. Food: the five years before each date, gardens left out");
    for (k, year) in at.iter().enumerate() {
        let mean = |f: &dyn Fn(&Seen) -> f64| worlds.iter().map(|w| f(&w[k])).sum::<f64>() / maps as f64;
        println!("\n{year}{:<18}{:>12}{:>14}{:>10}{:>8}{:>8}{:>12}", "", "meals, %", "made a day", "cheapest", "mean", "dearest", "spoiled, %");
        for (g, good) in pack.goods.iter().enumerate() {
            let x: Vec<f64> = (0..6).map(|i| mean(&|s| s.goods[g][i])).collect();
            println!("{:<22}{:>12.1}{:>14.1}{:>10.1}{:>8.1}{:>8.1}{:>12.1}", good.name, x[0], x[1], x[2], x[3], x[4], x[5]);
        }
        println!("people living by, %");
        for (r, recipe) in pack.recipes.iter().enumerate() {
            println!("  {:<20}{:>12.1}", recipe.name, mean(&|s| s.hands[r]));
        }
    }
}
