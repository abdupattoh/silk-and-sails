//! Calamities cost lives and roofs, and sickness travels.

use sim_core::config::Config;
use sim_core::World;

fn pack() -> Config {
    let mut c = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
    c.labour.settle_days = 0;
    c
}

/// Only the named calamity, and often.
fn only(name: &str, per_year: f64) -> World {
    let mut c = pack();
    c.events.retain(|e| e.name == name);
    c.events[0].per_year = per_year;
    World::new(c)
}

#[test]
fn a_fire_kills_and_burns() {
    let mut w = only("fire", 1000.0);
    let before: f64 = w.settlements.iter().map(|t| t.houses).sum();
    w.step();
    let after: f64 = w.settlements.iter().map(|t| t.houses).sum();
    assert!(after < before);
    assert!(w.settlements.iter().map(|t| t.died).sum::<u32>() > 0);
}

#[test]
fn a_sickness_keeps_to_its_years() {
    let mut w = only("plague", 50.0);
    let from = w.year();
    w.config.events[0].from_year = from + 1;
    w.config.events[0].until_year = from + 2;
    let year = |w: &mut World| {
        let before = w.news.len();
        for _ in 0..365 {
            w.step();
        }
        w.news.iter().skip(before).filter(|n| n.text.starts_with("plague at") || n.text.starts_with("plague reaches")).count()
    };
    assert_eq!(year(&mut w), 0);
    w.news.clear();
    assert!(year(&mut w) > 0);
    w.news.clear();
    assert_eq!(year(&mut w), 0);
}

#[test]
fn plague_travels_with_traders() {
    let mut w = only("plague", 4.0);
    // Not every outbreak gets out of its town, so give it several.
    for _ in 0..3 * 365 {
        w.step();
    }
    assert!(w.news.iter().any(|n| n.text.starts_with("plague reaches")), "{:?}", w.news.iter().map(|n| &n.text).collect::<Vec<_>>());
}
