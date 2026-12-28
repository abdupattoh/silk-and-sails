//! The trade ledger adds up.

use sim_core::config::Config;
use sim_core::ledger::Ledger;
use sim_core::World;

#[test]
fn what_one_town_sends_another_receives() {
    let mut config = Config::parse(include_str!("../../../../packs/northern_1400.toml")).unwrap();
    config.labour.settle_days = 0;
    let mut w = World::new(config);
    let mut ledger = Ledger::default();
    for _ in 0..200 {
        w.step();
        ledger.follow(&w);
    }
    let year = ledger.year();
    assert_eq!(year.days, 200);
    assert!(year.units() > 0.0);
    let (sent, got) = (0..w.settlements.len()).map(|s| year.balance(s)).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    assert!((sent - got).abs() < 1e-6 && (sent - year.value()).abs() < 1e-6 * year.value().max(1.0));
}
