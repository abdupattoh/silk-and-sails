//! Does crowding make pay fall? What a day's pay buys, what a hand on the land
//! wins, and how much better its tools and ways have become, as people multiply.
//!
//! Usage: pay PACK [OVERLAY...] [--maps N] [--at 1401,1500,1600]
//! The question is Q-075; the bound for England is [ref: crafts-mills-2020].

use sim_core::{config::Config, World};

const ROWS: [&str; 13] = [
    "people, x day 0",
    "towns lived in",
    "a day's pay buys, days of food: land",
    "crafts",
    "services",
    "grain, over its usual price",
    "food won a day by a hand on the land, meals",
    "upgrades on a workshop of the land",
    "farms' room in use, %",
    "grain made, % of what the ground could bear in a year",
    "since the date before, a year per 1,000: hunger",
    "sickness and calamity",
    "all other deaths",
];

fn look(w: &World, start: f64) -> [f64; ROWS.len()] {
    let foods: Vec<usize> = (0..w.config.goods.len()).filter(|&g| w.config.goods[g].food > 0.0).collect();
    let grain = w.config.goods.iter().position(|g| g.name == "grain").expect("grain");
    let (mut people, mut towns, mut dear) = (0.0, 0.0, 0.0);
    let (mut ground, mut tilled) = (0.0, 0.0);
    let mut pay = [[0.0; 2]; 3];
    let (mut won, mut hands, mut ups, mut shops, mut made, mut room) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for (s, town) in w.settlements.iter().enumerate().filter(|(_, t)| t.outside.is_none() && t.population > 0) {
        let heads = f64::from(town.population);
        people += heads;
        towns += 1.0;
        dear += heads * w.price(s, grain) / w.config.goods[grain].base_price;
        // What a day's food costs, where any is on sale.
        let day = foods.iter().filter(|&&g| town.stock[g] > 1e-6).map(|&g| w.price(s, g) / w.config.goods[g].food).fold(f64::INFINITY, f64::min);
        for (k, group) in town.groups.iter().enumerate().filter(|(k, _)| w.owners(s) != Some(*k)) {
            let kind = town.sites.get(k).map_or(2, |x| usize::from(w.config.recipes[x.recipe].land.is_empty()));
            if day.is_finite() && day > 0.0 {
                pay[kind][0] += group.people * group.earns / day;
                pay[kind][1] += group.people;
            }
        }
        // Crops that share the same ground are each counted at the whole of it,
        // so this is told by the grain farms alone.
        for (r, _) in w.config.recipes.iter().enumerate().filter(|(_, r)| r.output == "grain" && !r.land.is_empty()) {
            // The ground's ceiling is that of midsummer: this is what today allows.
            let season = 1.0 - (1.0 - w.config.recipes[r].winter) * w.winter();
            ground += w.holdings[s].land[r] * season * w.config.goods[grain].food;
            tilled += town.sites.iter().filter(|x| x.recipe == r).map(|x| x.made).sum::<f64>() * w.config.goods[grain].food;
        }
        for (k, site) in town.sites.iter().enumerate() {
            let recipe = &w.config.recipes[site.recipe];
            let food = w.config.goods.iter().find(|g| g.name == recipe.output).map_or(0.0, |g| g.food);
            if food > 0.0 && !recipe.land.is_empty() {
                won += site.made * food;
                hands += w.workers(s, k);
                ups += site.tech() as f64;
                shops += 1.0;
                made += site.made * food;
                room += site.capacity * food;
            }
        }
    }
    let buys = |k: usize| pay[k][0] / f64::max(pay[k][1], 1e-9);
    [people / start, towns, buys(0), buys(1), buys(2), dear / people, won / f64::max(hands, 1e-9), ups / f64::max(shops, 1.0), 100.0 * made / f64::max(room, 1e-9), 100.0 * tilled / f64::max(ground, 1e-9), 0.0, 0.0, 0.0]
}

fn main() {
    let (mut files, mut maps, mut at) = (Vec::new(), 4u64, vec![1401i64, 1500, 1600]);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--maps" => maps = args.next().and_then(|x| x.parse().ok()).expect("a number"),
            "--at" => at = args.next().expect("years").split(',').map(|x| x.parse().expect("a year")).collect(),
            _ => files.push(std::fs::read_to_string(&a).unwrap_or_else(|e| panic!("{a}: {e}"))),
        }
    }
    let layers: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let run = &|map: u64| {
        let mut c = Config::parse_layers(&files[0], &layers).expect("the pack and its layers");
        c.on_map(c.seed + map, 0);
        let mut w = World::new(c);
        let start: f64 = w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| f64::from(t.population)).sum();
        let mut ends = Vec::new();
        for &year in &at {
            // The mean of the five years before, looked at every ten days.
            let (mut sum, mut looks) = ([0.0; ROWS.len()], 0.0);
            let dead = |w: &World| [0, 1, 2].map(|k| w.settlements.iter().map(|t| t.deaths_by[k]).sum::<f64>());
            let (before, mut lived) = (dead(&w), 0.0);
            while w.year() < year {
                w.step();
                lived += w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| f64::from(t.population)).sum::<f64>() / 365.0;
                if w.year() >= year - 5 && w.day % 10 == 0 {
                    let now = look(&w, start);
                    (0..ROWS.len()).for_each(|i| sum[i] += now[i]);
                    looks += 1.0;
                }
            }
            let mut row = sum.map(|x| x / looks);
            for (k, now) in dead(&w).into_iter().enumerate() {
                row[ROWS.len() - 3 + k] = 1000.0 * (now - before[k]) / lived;
            }
            ends.push(row);
        }
        ends
    };
    let ends: Vec<Vec<[f64; ROWS.len()]>> = std::thread::scope(|s| {
        let all: Vec<_> = (0..maps).map(|m| s.spawn(move || run(m))).collect();
        all.into_iter().map(|h| h.join().expect("a world")).collect()
    });
    println!("{maps} maps, mean, and the lowest and highest map; the five years before each");
    println!("{:<46}{}", "", at.iter().map(|y| format!("{y:>22}")).collect::<String>());
    for (i, name) in ROWS.iter().enumerate() {
        let cells: String = (0..at.len())
            .map(|y| {
                let all: Vec<f64> = ends.iter().map(|e| e[y][i]).collect();
                let (low, high) = all.iter().fold((f64::MAX, f64::MIN), |(a, b), &x| (a.min(x), b.max(x)));
                format!("{:>22}", format!("{:.2} ({low:.2}-{high:.2})", all.iter().sum::<f64>() / maps as f64))
            })
            .collect();
        println!("{name:<46}{cells}");
    }
}
