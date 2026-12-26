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
                // The first transport goes everywhere.
                assert!((0..w.settlements.len()).all(|j| i == j || w.routes[0].get(i, j).is_some()));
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
        // Food and other goods together: households buy food first, so trade
        // that brings more of it can leave a little less for the rest.
        let all = |w: &World| met(w, |d, i| d.fed[i]) + met(w, |d, i| d.supplied[i]);
        let (a, b) = (all(&without), all(&with));
        assert!(b > a + 0.1, "pack {p}: meals plus needs {a:.2} without trade, {b:.2} with");
    }
}

#[test]
fn boats_stay_on_water() {
    for p in 0..PACKS.len() {
        let w = run(pack(p), 1);
        for (m, t) in w.config.transports.iter().enumerate().filter(|(_, t)| t.quay) {
            for a in 0..w.settlements.len() {
                for b in 0..w.settlements.len() {
                    let Some(route) = w.routes[m].get(a, b) else { continue };
                    let between = &route.path[1..route.path.len() - 1];
                    assert!(between.iter().all(|&i| t.cost.contains_key(&w.map.at(i))), "{}", t.name);
                }
            }
        }
    }
}

#[test]
fn fewer_berths_and_stalls_mean_queues_and_less_trade() {
    let mut open = World::new(pack(0));
    let mut tight = World::new(pack(0));
    for town in &mut tight.settlements {
        (town.stalls, town.berths) = (1, 1);
    }
    for _ in 0..600 {
        open.step();
        tight.step();
    }
    let queued = |w: &World| mean(w, |d| f64::from(d.queued));
    let shipped = |w: &World| w.totals.shipped.iter().sum::<f64>();
    assert!(queued(&tight) > queued(&open) * 2.0);
    assert!(shipped(&tight) < shipped(&open) * 0.8);
}

#[test]
fn ways_wear_in_shorten_journeys_and_fade() {
    let mut w = World::new(pack(0));
    let tiles = w.map.width * w.map.height;
    let ways = |w: &World| (0..tiles).filter(|&i| w.map.road(i) > 0).count();
    let days = |w: &World| {
        let towns = w.settlements.len();
        (0..towns * towns).filter_map(|i| w.routes[0].get(i / towns, i % towns)).map(|r| r.days).sum::<u32>()
    };
    let (none, before) = (ways(&w), days(&w));
    for _ in 0..600 {
        w.step();
    }
    let worn = ways(&w);
    assert!(none == 0 && worn > 20, "{worn} tiles");
    assert!(days(&w) < before, "{} days, was {before}", days(&w));
    w.traders.clear();
    for _ in 0..600 {
        w.step();
    }
    assert_eq!(ways(&w), 0);
    assert_eq!(days(&w), before);
}

#[test]
fn logging_samples_in_time_and_changes_nothing() {
    let plain = run(pack(0), 200);
    let mut w = World::new(pack(0));
    w.log = Some(sim_core::Log::new(&w, 10));
    for _ in 0..200 {
        w.step();
    }
    assert_eq!(plain.history.last().unwrap().price, w.history.last().unwrap().price);
    let log = w.log.unwrap();
    // A comment, a header and 20 samples.
    assert_eq!(log.world.lines().count(), 22);
    assert_eq!(log.towns.lines().count(), 2 + 20 * w.settlements.len());
    let columns = log.towns.lines().nth(1).unwrap().split(',').count();
    assert!(log.towns.lines().skip(2).all(|l| l.split(',').count() == columns));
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
#[ignore = "prints an experiment, run with --ignored --nocapture"]
fn does_water_transport_feed_more_people() {
    let mut totals = [0.0; 2];
    for seed in 0..12 {
        for (k, boats) in [false, true].into_iter().enumerate() {
            let mut c = pack(0);
            c.seed = seed;
            if !boats {
                c.transports.truncate(2);
                (c.transports[0].share, c.transports[1].share) = (0.75, 0.25);
            }
            let w = run(c, 800);
            totals[k] += met(&w, |d, i| d.fed[i]) / 12.0;
        }
    }
    println!("meals eaten over 12 maps: land only {:.3}, with boats {:.3}", totals[0], totals[1]);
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
            let last = w.history.last().unwrap();
            println!(
                "  fleet {:?} queued/d {:.1}",
                w.config.transports.iter().zip(&last.fleet).map(|(t, n)| format!("{} {n}", t.name)).collect::<Vec<_>>(),
                mean(&w, |d| f64::from(d.queued))
            );
            let tiles = w.map.width * w.map.height;
            println!(
                "  tracks {} roads {}",
                (0..tiles).filter(|&i| w.map.road(i) == 1).count(),
                (0..tiles).filter(|&i| w.map.road(i) == 2).count()
            );
            let broke = w.traders.iter().filter(|t| t.cash < 5.0 && t.cargo.is_none()).count();
            println!("  broke {broke}");
        }
    }
}
