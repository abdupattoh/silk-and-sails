//! How fast days are worked, and a fingerprint of where the world ends up: a
//! change meant only to speed things must leave the fingerprint as it was.
//!
//!     cargo run --release -p sim-core --example speed

use sim_core::folk::{Customs, Register};
use sim_core::{Config, World};

fn main() {
    for (name, text, years) in [("1400", include_str!("../../../packs/northern_1400.toml"), 20), ("1850", include_str!("../../../packs/steam_1850.toml"), 10)] {
        let mut w = World::new(Config::parse(text).expect("the pack"));
        let mut folk = Register::new(&w, Customs::read(include_str!("../../../assets/people/central_europe.toml")).expect("the names"));
        let started = std::time::Instant::now();
        let (mut core, mut print) = (std::time::Duration::ZERO, 0_u64);
        let mut mix = |x: u64| print = (print ^ x).wrapping_mul(0x100_0000_01b3);
        for day in 0..years * 365 {
            let t = std::time::Instant::now();
            w.step();
            core += t.elapsed();
            folk.follow(&w);
            mix(w.total_money().to_bits());
            if let Some(d) = w.history.back() {
                (0..w.settlements.len()).filter_map(|s| d.price.get(s)).flatten().for_each(|p| mix(p.to_bits()));
                d.population.iter().for_each(|&p| mix(u64::from(p)));
            }
            if day % 365 == 0 {
                w.settlements.iter().for_each(|s| mix(s.household_cash.to_bits()));
            }
        }
        mix(folk.people.len() as u64);
        let days = f64::from(years) * 365.0;
        println!("{name}: {:.0} days/s in the world alone, {:.0} with the register; fingerprint {print:016x}", days / core.as_secs_f64(), days / started.elapsed().as_secs_f64());
    }
}
