//! How long a world takes for so many days, and a print of it that changes if
//! anything in it does, to show that a change made for speed alone is no other.
//!
//!     cargo run --release -p sim-core --example days -- 1000 packs/northern_1400.toml \
//!         $(grep -v '#' trials/britain/bundle.txt)
//!
//! The pack comes first and the files after it are laid over it in turn.
//! `tools/build-fast.sh` learns from it what the engine is busiest with.

use sim_core::{Config, World};

fn main() {
    let mut words = std::env::args().skip(1);
    let days: u32 = words.next().and_then(|d| d.parse().ok()).expect("a number of days, a pack, and what lies over it");
    let files: Vec<String> = words.map(|f| std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("{f}: {e}"))).collect();
    let over: Vec<&str> = files[1..].iter().map(String::as_str).collect();
    let mut config = Config::parse_layers(&files[0], &over).expect("a pack");
    config.seed = 1;
    let mut w = World::new(config);
    w.headless = true;
    let began = std::time::Instant::now();
    for _ in 0..days {
        w.step();
    }
    let mut print = 0u64;
    let towns = w.settlements.iter().flat_map(|t| t.stock.iter().copied().chain([t.household_cash, t.market_cash, f64::from(t.population)]));
    for x in towns.chain(w.traders.iter().map(|t| t.cash)) {
        print = print.rotate_left(7).wrapping_mul(31) ^ x.to_bits();
    }
    println!("{days} days in {:.2} s, {} carriers, print {print:016x}", began.elapsed().as_secs_f64(), w.carriers());
}
