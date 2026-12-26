use sim_core::{Config, World};

fn config() -> Config {
    Config::parse(include_str!("../../../worlds/two_towns.toml")).unwrap()
}

fn run(config: Config, days: u32) -> World {
    let mut w = World::new(config);
    for _ in 0..days {
        w.step();
    }
    w
}

/// Mean price gap (second town minus first) over the last 200 days.
fn gap(w: &World) -> f64 {
    let last = &w.history[w.history.len() - 200..];
    last.iter().map(|d| d.price[1] - d.price[0]).sum::<f64>() / last.len() as f64
}

#[test]
fn trade_narrows_the_price_gap() {
    let mut alone = config();
    alone.traders.count = 0;
    let without = gap(&run(alone, 800));
    let with = gap(&run(config(), 800));
    println!("gap without traders {without:.2}, with {with:.2}");
    assert!(without > 5.0);
    assert!(with < without * 0.4);
}

#[test]
fn higher_toll_leaves_a_wider_gap() {
    let mut taxed = config();
    taxed.market.toll = 8.0;
    let low = gap(&run(config(), 800));
    let high = gap(&run(taxed, 800));
    println!("gap with low toll {low:.2}, high toll {high:.2}");
    assert!(high > low + 2.0);
}

#[test]
fn money_and_goods_are_accounted_for() {
    let mut w = World::new(config());
    let money = w.total_money();
    let goods = w.goods_in_world();
    for _ in 0..500 {
        w.step();
        assert!((w.total_money() - money).abs() < 1e-6);
        let expected = goods + w.totals.produced - w.totals.consumed;
        assert!((w.goods_in_world() - expected).abs() < 1e-6);
        assert!(w.traders.iter().all(|t| t.cash >= -1e-9 && t.cargo >= 0.0));
        assert!(w.settlements.iter().all(|s| s.stock >= -1e-9));
    }
}

#[test]
fn same_seed_same_history() {
    let a = run(config(), 300);
    let b = run(config(), 300);
    for (x, y) in a.history.iter().zip(&b.history) {
        assert_eq!(x.price, y.price);
        assert_eq!(x.on_road, y.on_road);
    }
}

#[test]
#[ignore = "prints a summary, run with --ignored --nocapture"]
fn summary() {
    for (count, toll) in [(0, 0.5), (50, 0.5), (300, 0.5), (1000, 0.5), (300, 8.0)] {
        let mut c = config();
        c.traders.count = count;
        c.market.toll = toll;
        let w = run(c, 800);
        let last = &w.history[w.history.len() - 200..];
        let mean = |f: &dyn Fn(&sim_core::Day) -> f64| last.iter().map(f).sum::<f64>() / 200.0;
        let lo = last.iter().map(|d| d.price[1]).fold(f64::MAX, f64::min);
        let hi = last.iter().map(|d| d.price[1]).fold(f64::MIN, f64::max);
        let rich = w.traders.iter().filter(|t| t.cash > 100.0).count();
        let broke = w.traders.iter().filter(|t| t.cash < 5.0).count();
        println!(
            "traders {count:4} toll {toll:3}: price A {:.2} B {:.2} (B range {lo:.2}-{hi:.2}) on road {:.0} richer {rich} broke {broke}",
            mean(&|d| d.price[0]), mean(&|d| d.price[1]), mean(&|d| d.on_road as f64)
        );
    }
}
