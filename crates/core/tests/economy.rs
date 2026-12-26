use sim_core::{Config, Day, World};

fn config() -> Config {
    Config::parse(include_str!("../../../worlds/northern_1400.toml")).unwrap()
}

fn run(config: Config, days: u32) -> World {
    let mut w = World::new(config);
    for _ in 0..days {
        w.step();
    }
    w
}

fn mean(w: &World, f: impl Fn(&Day) -> f64) -> f64 {
    let last = &w.history[w.history.len() - 200..];
    last.iter().map(f).sum::<f64>() / last.len() as f64
}

fn good(w: &World, name: &str) -> usize {
    w.config.good_index(name).unwrap()
}

#[test]
fn money_is_closed_and_goods_are_accounted_for() {
    let mut w = World::new(config());
    let goods = w.config.goods.len();
    let money = w.total_money();
    let start: Vec<f64> = (0..goods).map(|g| w.goods_in_world(g)).collect();
    for _ in 0..600 {
        w.step();
        assert!((w.total_money() - money).abs() < 1e-5, "money drifted on day {}", w.day);
        for g in 0..goods {
            let t = &w.totals;
            let expected = start[g] + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g];
            assert!((w.goods_in_world(g) - expected).abs() < 1e-5, "good {g} on day {}", w.day);
        }
        assert!(w.traders.iter().all(|t| t.cash >= -1e-6));
        for s in &w.settlements {
            assert!(s.stock.iter().all(|&x| x >= -1e-6));
            assert!(s.household_cash >= -1e-6);
            assert!(s.sites.iter().all(|x| x.cash >= -1e-6));
        }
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
fn towns_depend_on_each_other() {
    let mut alone = config();
    alone.traders.count = 0;
    let without = run(alone, 800);
    let with = run(config(), 800);
    // Ackerfeld has no salt, fish or weavers of its own.
    assert_eq!(mean(&without, |d| d.supplied[0]), 0.0);
    assert!(mean(&with, |d| d.supplied[0]) > 0.15);
    // Steinhafen has no sheep and no fields, so no cloth without imported wool.
    let cloth = good(&with, "cloth");
    assert!(with.totals.made[cloth] > 10.0 * without.totals.made[cloth].max(1.0));
}

#[test]
fn goods_that_spoil_fast_stay_near_home() {
    let w = run(config(), 800);
    let shipped = |name| w.totals.shipped[good(&w, name)];
    assert!(shipped("grain") > 10.0 * shipped("bread"));
    assert!(shipped("salt") > 10.0 * shipped("fresh fish"));
}

#[test]
#[ignore = "prints a summary, run with --ignored --nocapture"]
fn summary() {
    for (label, count, toll) in [("no traders", 0, 0.5), ("base", 300, 0.5), ("toll 8", 300, 8.0), ("100 traders", 100, 0.5)] {
        let mut c = config();
        c.traders.count = count;
        c.market.toll = toll;
        let w = run(c, 1500);
        println!("\n== {label}");
        for s in 0..2 {
            let town = &w.settlements[s];
            println!(
                "{:11} fed {:.2} supplied {:.2} households {:.0} market {:.0}  levels {}",
                w.config.settlements[s].name,
                mean(&w, |d| d.fed[s]),
                mean(&w, |d| d.supplied[s]),
                town.household_cash,
                town.market_cash,
                town.sites.iter().map(|x| format!("{}={:.2}", w.config.recipes[x.recipe].name, x.level)).collect::<Vec<_>>().join(" ")
            );
        }
        for (g, good) in w.config.goods.iter().enumerate() {
            println!(
                "  {:12} price {:6.2} | {:6.2}  made/d {:6.1} shipped/d {:6.1} spoiled/d {:6.1}",
                good.name,
                mean(&w, |d| d.price[0][g]),
                mean(&w, |d| d.price[1][g]),
                w.totals.made[g] / 1500.0,
                w.totals.shipped[g] / 1500.0,
                w.totals.spoiled[g] / 1500.0
            );
        }
        let traders: f64 = w.traders.iter().map(|t| t.cash).sum();
        let broke = w.traders.iter().filter(|t| t.cash < 5.0 && t.cargo.is_none()).count();
        println!("  trader cash {traders:.0}, broke {broke}, total {:.0}", w.total_money());
    }
}
