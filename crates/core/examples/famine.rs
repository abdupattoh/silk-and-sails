//! The harvests of 1315 to 1317 again: grain and beans 40, 60 and 10% short in
//! every town, one year after another, against the same worlds without. How
//! many die, of what, and who goes hungry?
//!
//! Usage: famine PACK [OVERLAY...] [--maps N] [--settle YEARS]
//! The harvests are from [ref: slavin-great-famine], and about a tenth of the
//! English died [ref: davenport-2024].

use sim_core::{config::Config, Trouble, World};

fn main() {
    let (mut files, mut maps, mut settle) = (Vec::new(), 4u64, 30u64);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut number = || args.next().and_then(|x| x.parse().ok()).expect("a number");
        match a.as_str() {
            "--maps" => maps = number(),
            "--settle" => settle = number(),
            _ => files.push(std::fs::read_to_string(&a).unwrap_or_else(|e| panic!("{a}: {e}"))),
        }
    }
    let layers: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let run = |map: u64, short: bool| {
        let mut c = Config::parse_layers(&files[0], &layers).expect("the pack and its layers");
        c.on_map(c.seed + map, 0);
        // Kept apart from this: other bad years, and plague.
        c.events.retain(|e| e.name == "harvest failure");
        assert_eq!(c.events.len(), 1, "the pack's own bad harvests, to be set to these");
        (c.events[0].per_year, c.events[0].radius_tiles) = (0.0, 1e9);
        let mut w = World::new(c);
        (0..settle * 365).for_each(|_| w.step());
        let people = |w: &World| w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| f64::from(t.population)).sum::<f64>();
        let hunger = |w: &World| w.settlements.iter().map(|t| t.deaths_by[0]).sum::<f64>();
        let start = people(&w);
        let mut rows = Vec::new();
        for lost in [0.4, 0.6, 0.1, 0.0, 0.0] {
            let had = hunger(&w);
            if short {
                w.config.events[0].output = ["grain", "beans"].map(|g| (g.to_string(), 1.0 - lost)).into();
                w.troubles.push(Trouble { carried_from: None, great: false, kind: 0, town: 0, until: w.day + 365 });
            }
            let (mut missed, mut worst) = (0.0, 0f64);
            for _ in 0..365 {
                w.step();
                let all = people(&w);
                let fed = w.settlements.iter().filter(|t| t.outside.is_none()).map(|t| f64::from(t.population) * t.fed).sum::<f64>() / all;
                missed += (1.0 - fed) / 365.0;
                worst = worst.max(1.0 - fed);
            }
            rows.push([(hunger(&w) - had) / start, missed, worst, people(&w) / start]);
        }
        rows
    };
    let ends: Vec<[Vec<[f64; 4]>; 2]> = std::thread::scope(|s| {
        let all: Vec<_> = (0..maps).map(|m| (s.spawn(move || run(m, false)), s.spawn(move || run(m, true)))).collect();
        all.into_iter().map(|(a, b)| [a.join().unwrap(), b.join().unwrap()]).collect()
    });
    println!("mean of {maps} maps after {settle} years; harvests 40, 60 and 10% short, then two good ones");
    println!("year   died of hunger, % of people   meals missed   on the worst day   people, x the start");
    println!("       usual      famine             usual famine   usual  famine      usual  famine");
    let mean = |arm: usize, y: usize, k: usize| ends.iter().map(|e| e[arm][y][k]).sum::<f64>() / maps as f64;
    for y in 0..5 {
        let p = |arm, k| 100.0 * mean(arm, y, k);
        println!("{}      {:5.2}      {:5.2}              {:4.1}% {:4.1}%    {:4.1}%  {:4.1}%       {:.3}  {:.3}", y + 1, p(0, 0), p(1, 0), p(0, 1), p(1, 1), p(0, 2), p(1, 2), mean(0, y, 3), mean(1, y, 3));
    }
    let more: f64 = (0..5).map(|y| 100.0 * (mean(1, y, 0) - mean(0, y, 0))).sum();
    println!("more deaths from hunger over five years: {more:.1}% of the people");
}
