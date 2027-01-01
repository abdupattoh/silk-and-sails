//! Which places pass for towns of 5,000 people and more: the largest, those that
//! opened as market towns, or villages whose craftsmen are many (Q-101).
//!
//!     cargo run --release -p sim-core --example towns -- PACK [OVERLAY...]
//!
//! Maps 1 to 4, ten years on. `inside` leaves out those who work the land, as the
//! scorecard does.

use sim_core::{Config, World};

const YEARS: u32 = 10;
const TOWNS: usize = 11;

fn main() {
    let files: Vec<String> = std::env::args().skip(1).map(|f| std::fs::read_to_string(&f).unwrap()).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let runs: Vec<_> = (1..=4)
        .map(|map| {
            let mut config = Config::parse_layers(&files[0], &over).unwrap();
            config.on_map(map, 0);
            std::thread::spawn(move || tell(map, config))
        })
        .collect();
    for run in runs {
        println!("{}", run.join().unwrap());
    }
}

fn tell(map: u64, config: Config) -> String {
    let mut world = World::new(config);
    let mut by_size: Vec<usize> = (0..world.settlements.len()).filter(|&s| world.settlements[s].outside.is_none()).collect();
    by_size.sort_by_key(|&s| std::cmp::Reverse(world.settlements[s].population));
    for _ in 0..365 * YEARS {
        world.step();
    }
    let all: f64 = by_size.iter().map(|&s| f64::from(world.settlements[s].population)).sum();
    let mut out = format!("map {map}, year {YEARS}");
    for (name, places) in [("largest", &by_size[..1]), ("market towns", &by_size[1..=TOWNS]), ("villages", &by_size[TOWNS + 1..])] {
        let people: f64 = places.iter().map(|&s| f64::from(world.settlements[s].population)).sum();
        let inside: Vec<f64> = places.iter().map(|&s| world.settlements[s].townsfolk(&world.config.recipes)).collect();
        let towns: Vec<f64> = inside.iter().copied().filter(|n| n * world.head() >= 5000.0).collect();
        let share = |n: f64| 100.0 * n / all;
        out += &format!(
            "\n  {name:<13} {:>3} places, {:>4.1}% of people, {:>4.1}% inside; {:>2} pass for towns, with {:>4.1}%",
            places.len(), share(people), share(inside.iter().sum()), towns.len(), share(towns.iter().sum())
        );
    }
    out
}
