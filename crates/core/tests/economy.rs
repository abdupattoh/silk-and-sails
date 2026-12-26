use sim_core::{Config, Day, Terrain, World};

const PACKS: [&str; 2] = [
    include_str!("../../../packs/northern_1400.toml"),
    include_str!("../../../packs/steam_1850.toml"),
];

fn pack(i: usize) -> Config {
    Config::parse(PACKS[i]).unwrap()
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

/// Population-weighted share of a need that was met.
fn met(w: &World, f: impl Fn(&Day, usize) -> f64) -> f64 {
    let people: u32 = w.settlements.iter().map(|s| s.population).sum();
    mean(w, |d| {
        w.settlements.iter().enumerate().map(|(i, s)| f(d, i) * f64::from(s.population)).sum::<f64>()
    }) / f64::from(people)
}

#[test]
fn money_is_closed_and_goods_are_accounted_for() {
    for p in 0..PACKS.len() {
        let mut w = World::new(pack(p));
        let goods = w.config.goods.len();
        let money = w.total_money();
        let start: Vec<f64> = (0..goods).map(|g| w.goods_in_world(g)).collect();
        for _ in 0..400 {
            w.step();
            assert!((w.total_money() - money).abs() < 1e-4, "money drifted on day {}", w.day);
            for g in 0..goods {
                let t = &w.totals;
                let expected = start[g] + t.made[g] - t.used[g] - t.eaten[g] - t.spoiled[g];
                assert!((w.goods_in_world(g) - expected).abs() < 1e-4, "good {g} on day {}", w.day);
            }
            assert!(w.traders.iter().all(|t| t.cash >= -1e-6));
            assert!(w.settlements.iter().all(|s| s.household_cash >= -1e-6
                && s.stock.iter().all(|&x| x >= -1e-6)));
        }
    }
}

#[test]
fn same_seed_same_world_and_history() {
    let a = run(pack(0), 300);
    let b = run(pack(0), 300);
    assert!(a.settlements.iter().zip(&b.settlements).all(|(x, y)| x.tile == y.tile));
    for (x, y) in a.history.iter().zip(&b.history) {
        assert_eq!(x.price, y.price);
        assert_eq!(x.on_road, y.on_road);
    }
}

#[test]
fn towns_stand_on_land_and_can_reach_each_other() {
    for seed in 0..30 {
        for p in 0..PACKS.len() {
            let mut c = pack(p);
            c.seed = seed;
            c.traders.count = 0;
            let w = World::new(c);
            assert_eq!(w.settlements.len(), w.config.map.settlements, "seed {seed}");
            for (i, s) in w.settlements.iter().enumerate() {
                assert!(!matches!(w.map.at(s.tile), Terrain::Sea | Terrain::River | Terrain::Mountain));
                assert!((0..w.settlements.len()).all(|j| i == j || w.routes.get(i, j).is_some()));
            }
        }
    }
}

#[test]
fn trade_supplies_what_towns_cannot_make() {
    for p in 0..PACKS.len() {
        let mut alone = pack(p);
        alone.traders.count = 0;
        let without = run(alone, 800);
        let with = run(pack(p), 800);
        let (a, b) = (met(&without, |d, i| d.supplied[i]), met(&with, |d, i| d.supplied[i]));
        assert!(b > a + 0.05, "pack {p}: needs met {a:.2} without trade, {b:.2} with");
    }
}

#[test]
fn a_bad_pack_is_refused_with_a_reason() {
    let typo = PACKS[0].replace("toll = 0.5", "tol = 0.5");
    assert!(Config::parse(&typo).unwrap_err().contains("tol"));
    let dangling = PACKS[0].replace("output = \"cloth\"", "output = \"silk\"");
    assert!(Config::parse(&dangling).unwrap_err().contains("silk"));
}

#[test]
fn a_bigger_world_still_runs() {
    let mut c = pack(0);
    (c.map.width, c.map.height, c.map.settlements) = (160, 100, 60);
    c.traders.count = 8000;
    let w = run(c, 100);
    assert_eq!(w.settlements.len(), 60);
}

#[test]
#[ignore = "prints a summary, run with --ignored --nocapture"]
fn summary() {
    for p in 0..PACKS.len() {
        for count in [0, pack(p).traders.count] {
            let mut c = pack(p);
            c.traders.count = count;
            let started = std::time::Instant::now();
            let w = run(c, 1000);
            println!(
                "\n== {} with {count} traders ({:?}): meals {:.2}, needs {:.2}",
                w.config.name,
                started.elapsed(),
                met(&w, |d, i| d.fed[i]),
                met(&w, |d, i| d.supplied[i])
            );
            for (i, s) in w.settlements.iter().enumerate() {
                println!(
                    "  {:11} pop {:3} meals {:.2} needs {:.2} level {:.2}  {}",
                    s.name,
                    s.population,
                    mean(&w, |d| d.fed[i]),
                    mean(&w, |d| d.supplied[i]),
                    w.money_level(i),
                    s.sites.iter().map(|x| format!("{} {:.0}@{:.1}", w.config.recipes[x.recipe].name, x.capacity, x.level)).collect::<Vec<_>>().join(", ")
                );
            }
            for (g, good) in w.config.goods.iter().enumerate() {
                println!("  {:12} made/d {:7.1} shipped/d {:7.1}", good.name, w.totals.made[g] / 1000.0, w.totals.shipped[g] / 1000.0);
            }
            let broke = w.traders.iter().filter(|t| t.cash < 5.0 && t.cargo.is_none()).count();
            println!("  broke {broke}");
        }
    }
}
