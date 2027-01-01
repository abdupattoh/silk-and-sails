//! How large a saved world is, and how long it takes to write and read.
//! `cargo run --release --example saved -- PACK YEARS [LAYER...]`
use sim_core::{config::Config, folk::{Customs, Register}, ledger::Ledger, save, World};
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let read = |p: &String| std::fs::read_to_string(p).unwrap();
    let layers: Vec<String> = args[2..].iter().map(read).collect();
    let config = Config::parse_layers(&read(&args[0]), &layers.iter().map(String::as_str).collect::<Vec<_>>()).unwrap();
    let years: u32 = args[1].parse().unwrap();
    let mut w = World::new(config);
    let mut folk = Register::new(&w, Customs::read(include_str!("../../../assets/people/britain.toml")).unwrap());
    let mut ledger = Ledger::default();
    for year in 0..=years {
        if [1, 5, 10, 25, 50, 100, 150].contains(&year) || year == years {
            let t = Instant::now();
            let file = save::write("v0", &w, &folk, &ledger).unwrap();
            let wrote = t.elapsed();
            let t = Instant::now();
            let saved = save::read(&file).unwrap();
            println!("year {year}: {} KB, written in {wrote:.1?}, read in {:.1?}, {} people by name, can go on: {}", file.len() / 1000, t.elapsed(), folk.people.len(), saved.live.is_ok());
            println!("  {}", save::parts(&file).unwrap());
        }
        for _ in 0..w.config.seasons.year_days {
            w.step();
            folk.follow(&w);
            ledger.follow(&w);
        }
    }
}
